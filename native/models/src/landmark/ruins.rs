//! The ruins of a stone hall: stumps of coursed wall, a doorway whose arch has half
//! fallen, rubble on a flagged floor, and ivy.

use std::f64::consts::{FRAC_PI_2, PI};

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Surface, Wind};
use crate::model::{Collider, Model};
use crate::number::real;

use super::kit::{Chance, Coursing, Kit, THIN_SIDES};
use super::palette::{
  DARK_TIMBER, FIELD_STONE, GREY_STONE, HEDGE_GREEN, MOSSY_STONE, STONE_MOTTLE,
};

/// Width and depth of the hall's floor, in metres, and how high it stands: a hall of
/// 36 ft by 24 ft, a manor's or a small priory's.
const FLOOR: [f64; 3] = [11.0, 0.14, 7.2];

/// Thickness of the walls, in metres: 2 ft 4 in of rubble between two faces.
const WALL: f64 = 0.7;

/// What is left of the back wall, from west to east: where each stretch starts and
/// ends along x, and how high it still stands, in metres. The doorway is the gap
/// between the third and the fourth.
const BACK: [(f64, f64, f64); 5] = [
  (-5.5, -3.6, 3.4),
  (-3.6, -1.9, 2.1),
  (-1.9, -0.9, 3.0),
  (0.9, 2.6, 3.0),
  (2.6, 5.0, 1.3),
];

/// What is left of the west wall, from north to south: where each stretch starts and
/// ends along z, measured from the back wall, and its height, in metres.
const WEST: [(f64, f64, f64); 2] = [(0.0, 2.4, 2.5), (2.4, 4.6, 0.9)];

/// The doorway's arch: its radius to the middle of its ring, the height it springs
/// from, and how many of its stones there were, in metres. A 6 ft doorway under a
/// round arch.
const ARCH: (f64, f64, usize) = (1.08, 2.25, 11);

/// How many of the arch's stones still stand, counted from its west springing.
const STANDING: usize = 7;

/// Depth of an arch stone from its inner face to its outer, in metres.
const ARCH_RING: f64 = 0.36;

/// How many blocks of rubble lie about, and the least and the most a block's side is,
/// in metres.
const RUBBLE: (usize, f64, f64) = (26, 0.22, 0.6);

/// How many ivy leaves cover the tall stump of wall up close, and a leaf's length
/// and width in metres.
const IVY: (usize, f64, f64) = (2_600, 0.09, 0.08);

/// How the stones are dressed: tool marks 12 cm apart and 1.2 cm deep, softened by
/// weather.
const DRESSED: (f64, f64) = (0.12, 0.012);

/// Seed of the stones. Any fixed number serves.
const SEED: u32 = 4_101;

/// Adds one stretch of wall along x from `from` to `to`, its middle `south` of the
/// origin, turned by a quarter if `turned` (then along z, with x and z exchanged).
fn stretch(kit: &mut Kit, span: (f64, f64), across: f64, tall: f64, turned: bool, seed: u32) {
  let stone = Paint::new(FIELD_STONE, Surface::Masonry).mottled(STONE_MOTTLE);
  let (from, to) = span;
  let middle = (from + to) / 2.0;
  let (x, z, half_x, half_z) = if turned {
    (across, middle, WALL / 2.0, (to - from) / 2.0)
  } else {
    (middle, across, (to - from) / 2.0, WALL / 2.0)
  };

  kit.collide(Collider::rect(x, z, half_x, half_z, tall));

  if kit.is_horizon() {
    kit.boxed(
      [half_x * 2.0, tall, half_z * 2.0],
      Vec3::new(x, 0.0, z),
      &stone,
    );

    return;
  }

  kit.coursed(
    &Coursing {
      length: to - from,
      base: 0.0,
      height: tall,
      thickness: WALL,
      course: 0.24,
      stone: 0.46,
      loops: false,
      segments: 1,
    },
    move |point| {
      if turned {
        // A quarter turn: the run's length along +z, its thickness along -x.
        Vec3::new(across - point.z, point.y, from + point.x)
      } else {
        Vec3::new(from + point.x, point.y, across + point.z)
      }
    },
    &stone,
    seed,
  );
}

/// Builds the ruins: the back wall along the north, the doorway in it facing south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let north = -FLOOR[2] / 2.0 + WALL / 2.0;
  let mossy = Paint::new(MOSSY_STONE, Surface::Stone).mottled(STONE_MOTTLE * 1.5);
  let grey = Paint::new(GREY_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let mut chance = Chance::new(SEED, 0);

  // The floor: what is left of the flags, sunk and mossed over.
  kit.hewn_at(FLOOR, Vec3::ZERO, (0.6, 0.03), &mossy, SEED);

  if kit.is_horizon() {
    // The wall's stumps as three blocks and the west wall as one.
    for (span, tall) in [((-5.5, -0.9), 2.9), ((0.9, 2.6), 3.0), ((2.6, 5.0), 1.3)] {
      stretch(&mut kit, span, north, tall, false, SEED);
    }

    stretch(
      &mut kit,
      (north, north + 4.6),
      -FLOOR[0] / 2.0 + WALL / 2.0,
      2.0,
      true,
      SEED,
    );

    return kit.finish();
  }

  for (number, (from, to, tall)) in BACK.into_iter().enumerate() {
    stretch(
      &mut kit,
      (from, to),
      north,
      tall,
      false,
      SEED + 1 + u32::try_from(number).unwrap_or(0),
    );
  }

  for (number, (from, to, tall)) in WEST.into_iter().enumerate() {
    stretch(
      &mut kit,
      (north + WALL / 2.0 + from, north + WALL / 2.0 + to),
      -FLOOR[0] / 2.0 + WALL / 2.0,
      tall,
      true,
      SEED + 10 + u32::try_from(number).unwrap_or(0),
    );
  }

  // The arch: its stones stand from the west springing up over the crown; the rest
  // lie where they fell.
  let (radius, spring, stones) = ARCH;
  let step = PI / real(stones);
  let block = [radius * step * 0.96, ARCH_RING, WALL * 0.95];

  for stone in 0..STANDING {
    let angle = PI - step * (real(stone) + 0.5);
    let frame = Frame::IDENTITY
      .moved(Vec3::Y * (-ARCH_RING / 2.0))
      .turned_about(Vec3::Z, angle - FRAC_PI_2)
      .moved(Vec3::new(
        radius * angle.cos(),
        spring + radius * angle.sin(),
        north,
      ));

    kit.hewn(
      block,
      &frame,
      DRESSED,
      &grey.toned(chance.tone(0.1)),
      chance.seed(),
    );
  }

  for fallen in 0..stones - STANDING {
    let frame = Frame::IDENTITY
      .turned_about(Vec3::X, chance.about(0.5))
      .turned_y(chance.angle())
      .moved(Vec3::new(
        0.5 + chance.unit() * 1.6,
        FLOOR[1] - 0.04,
        north + 0.7 + chance.unit() * 1.6 + 0.3 * real(fallen),
      ));

    kit.hewn(
      block,
      &frame,
      DRESSED,
      &grey.toned(chance.tone(0.1)),
      chance.seed(),
    );
  }

  // Rubble and ivy are kept at every level but the horizon: the fallen stones are a
  // fifth of what the floor shows, and the ivy an eighth of the back wall's face.

  // Rubble: the walls' stones, lying about the floor, thickest under the walls.
  for _ in 0..RUBBLE.0 {
    let side = chance.between(RUBBLE.1, RUBBLE.2);
    let near_wall = chance.unit().powi(2);
    let frame = Frame::IDENTITY
      .turned_about(Vec3::Z, chance.about(0.4))
      .turned_y(chance.angle())
      .moved(Vec3::new(
        chance.about(FLOOR[0] / 2.0 - 0.6),
        FLOOR[1] - side * 0.15,
        north + WALL + near_wall * (FLOOR[2] - WALL * 2.0),
      ));

    kit.hewn(
      [
        side,
        side * chance.between(0.5, 0.8),
        side * chance.between(0.6, 1.0),
      ],
      &frame,
      DRESSED,
      &mossy.toned(chance.tone(0.15)),
      chance.seed(),
    );
  }

  // Ivy over the tall stump at the west end: stems up the face, then the leaves.
  let (from, to, tall) = BACK[0];
  let face = north + WALL / 2.0 + 0.02;
  let stem = Paint::new(DARK_TIMBER, Surface::Bark);

  for strand in 0..5 {
    let x = from + 0.3 + (to - from - 0.6) * real(strand) / 4.0;

    kit.rod(
      (Vec3::new(x, 0.0, face), 0.022),
      (
        Vec3::new(x + chance.about(0.4), tall * chance.between(0.7, 1.0), face),
        0.008,
      ),
      THIN_SIDES,
      &stem,
    );
  }

  kit.leaves_up_to(
    IVY.0,
    (IVY.1, IVY.2),
    0.16,
    |chance| {
      // Thickest low down and toward the corner, thinning upward.
      let up = chance.unit().powf(1.5) * tall * 1.02;

      (
        Vec3::new(chance.between(from, to), up, face + chance.unit() * 0.05),
        Vec3::new(chance.about(0.3), 0.3, 1.0),
      )
    },
    &Paint::new(HEDGE_GREEN, Surface::Leaf).blown(Wind::Even(0.2)),
    SEED,
  );
  kit.finish()
}
