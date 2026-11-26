//! Ruins: a cracked floor with broken pillars, a surviving lintel and headstones.

use std::f64::consts::{FRAC_PI_2, PI};

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::{real, whole};
use crate::shape::{block, frustum, prism, scatter};

use super::kit::{Kit, rock_paint};
use super::palette::{FIELD_STONE, MOSSY_STONE, STONE_MOTTLE};

/// Width (x) and depth (z) of the footing course, in metres. Same values as the lower
/// slab in `renderer/models/landmarks/ruins.js`: a hall of 8 by 7 m.
const FOOTING: (f64, f64) = (8.0, 7.0);

/// Height of the footing course, in metres: one easy step.
const FOOTING_HEIGHT: f64 = 0.15;

/// Width and depth of the paved floor, in metres. Same values as the upper slab in
/// ruins.js.
const FLOOR: (f64, f64) = (7.0, 6.0);

/// Height of the floor above the ground, in metres: a second step. (ruins.js has 0.4,
/// knee height, which nobody could walk onto.)
const FLOOR_HEIGHT: f64 = 0.3;

/// Side of a flagstone, in metres: flags are cut 0.6 to 1 m.
const FLAG: f64 = 1.0;

/// Width of the joint between flags, in metres: opened by frost and roots.
const JOINT: f64 = 0.05;

/// How far a flag has sunk or heaved, at most, in metres.
const HEAVE: f64 = 0.025;

/// Where each pillar stands and how much of it is left: x, z and height in metres. The
/// first two still carry the lintel. Positions and heights from `stumps` in ruins.js,
/// with the middle back stump raised to the lintel's other end.
const PILLARS: [(f64, f64, f64); 5] = [
  (-2.6, -2.2, 4.6),
  (0.0, -2.2, 4.6),
  (2.6, -2.2, 2.1),
  (-2.6, 2.2, 1.2),
  (2.6, 2.2, 3.4),
];

/// The least height of pillar that shows from the horizon, in metres: the stumps are
/// lost against the ground there.
const SEEN_FROM_AFAR: f64 = 3.0;

/// Radius of a pillar at its foot, in metres. Same value as in ruins.js.
const PILLAR_FOOT: f64 = 0.48;

/// Radius of a pillar at 4.6 m, in metres. Same value as in ruins.js.
const PILLAR_TOP: f64 = 0.42;

/// Height of the tallest pillars, where the taper ends, in metres.
const PILLAR_FULL: f64 = 4.6;

/// Height of one drum of a pillar, in metres: columns were raised in drums a man and a
/// hoist could set.
const DRUM: f64 = 0.75;

/// How far a drum has shifted off the one below, at most, in metres.
const DRUM_SLIP: f64 = 0.03;

/// Side of a pillar's square base, in metres. Same value as in ruins.js.
const BASE_SIDE: f64 = 1.15;

/// Height of a pillar's base, in metres. Same value as in ruins.js.
const BASE_HEIGHT: f64 = 0.3;

/// How many sides a pillar has up close.
const PILLAR_SIDES: usize = 20;

/// Height and depth of the lintel, in metres. Same values as in ruins.js.
const LINTEL: (f64, f64) = (0.5, 0.9);

/// How far the lintel overhangs the pillars it rests on, in metres.
const LINTEL_OVERHANG: f64 = 0.5;

/// Where the fallen pillar's first drum lies (x, z) and the turn of the line they fell
/// along, in radians. From the fallen column in ruins.js.
const FALLEN: (f64, f64, f64) = (-0.6, 1.2, 0.5);

/// How many drums the fallen pillar broke into.
const FALLEN_DRUMS: usize = 4;

/// The gap the fallen drums rolled apart by, in metres.
const FALLEN_GAP: f64 = 0.12;

/// Tumbled blocks: x, z, turn in radians and size in metres. Same values as `blocks` in
/// ruins.js, less the one where the fallen pillar now lies.
const BLOCKS: [(f64, f64, f64, f64); 4] = [
  (1.4, 3.6, 0.3, 0.9),
  (-1.2, 3.9, 1.1, 0.7),
  (3.9, 0.4, 0.7, 0.8),
  (-4.0, -0.6, 0.2, 1.0),
];

/// A block's height and depth as shares of its size. Same values as in ruins.js.
const BLOCK_SHAPE: (f64, f64) = (0.6, 0.8);

/// Headstones: x, z and lean in radians. Same values as `plots` in ruins.js.
const GRAVES: [(f64, f64, f64); 5] = [
  (-5.2, 1.6, 0.1),
  (-5.6, -1.2, -0.12),
  (5.3, 2.4, 0.08),
  (5.9, -0.4, -0.2),
  (4.6, -3.4, 0.15),
];

/// Width, height and thickness of a headstone, in metres: width and thickness as in
/// ruins.js, height its 0.9 m slab and round top together.
const HEADSTONE: (f64, f64, f64) = (0.55, 1.15, 0.14);

/// How far a headstone is set into the ground, in metres.
const HEADSTONE_SET: f64 = 0.15;

/// How many times more a headstone is turned than it leans. Same value as in ruins.js.
const HEADSTONE_TWIST: f64 = 3.0;

/// How many straight pieces a headstone's round top is cut into up close.
const HEADSTONE_ARC: usize = 8;

/// Colour of the pillars. Same value as `stone` in ruins.js.
const PILLAR_STONE: [u8; 3] = [0xb8, 0xb2, 0xa3];

/// Colour of the floor. Same value as the upper slab in ruins.js.
const FLOOR_STONE: [u8; 3] = [0xa3, 0x9d, 0x8f];

/// Seed of the flags' heave and the drums' slip. Any fixed number serves.
const SEED: u32 = 5_501;

/// A pillar's radius at a height above the floor.
fn pillar_radius(height: f64) -> f64 {
  PILLAR_FOOT + (PILLAR_TOP - PILLAR_FOOT) * (height / PILLAR_FULL).clamp(0.0, 1.0)
}

/// Adds a run of drums from `from` along `step` (the drum's axis and height), `count`
/// of them, each slipped a little off the last.
fn drums(kit: &mut Kit, from: Vec3, step: Vec3, count: usize, first_height: f64, paint: &Paint) {
  let axis = step.unit_or(Vec3::Y);
  let sides = kit.sides(PILLAR_SIDES);

  for at in 0..count {
    let foot = from + step * real(at);
    let slip = Vec3::new(scatter(foot, SEED), 0.0, scatter(foot, SEED + 1)) * DRUM_SLIP;
    let low = first_height + step.length() * real(at);
    let shape = frustum(
      pillar_radius(low),
      pillar_radius(low + step.length()),
      step.length(),
      sides,
    )
    .placed(&Frame::along(axis, foot + slip));

    kit.add(&shape, paint, Shading::Soft);
  }
}

/// Builds the ruins.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let stone = Paint::new(PILLAR_STONE, Surface::Stone).mottled(STONE_MOTTLE);
  let mossy = rock_paint(MOSSY_STONE);
  let floor = Paint::new(FLOOR_STONE, Surface::Stone).mottled(STONE_MOTTLE);

  if !kit.is_horizon() {
    let footing = [FOOTING.0, FOOTING_HEIGHT, FOOTING.1];

    kit.boxed(footing, Vec3::ZERO, &rock_paint(FIELD_STONE));
  }

  if kit.detail().is_near() {
    let (across, down) = (whole(FLOOR.0 / FLAG), whole(FLOOR.1 / FLAG));

    for row in 0..down {
      for column in 0..across {
        let middle = Vec3::new(
          (real(column) + 0.5) * FLAG - FLOOR.0 / 2.0,
          FOOTING_HEIGHT,
          (real(row) + 0.5) * FLAG - FLOOR.1 / 2.0,
        );
        let height = FLOOR_HEIGHT - FOOTING_HEIGHT - HEAVE * (1.0 + scatter(middle, SEED)) / 2.0;

        kit.boxed([FLAG - JOINT, height, FLAG - JOINT], middle, &floor);
      }
    }
  } else {
    let slab = [FLOOR.0, FLOOR_HEIGHT - FOOTING_HEIGHT, FLOOR.1];

    kit.boxed(slab, Vec3::Y * FOOTING_HEIGHT, &floor);
  }

  for (x, z, height) in PILLARS {
    let foot = Vec3::new(x, FLOOR_HEIGHT, z);

    // From the horizon only the pillars that stand above the rest still show.
    if kit.is_horizon() && height < SEEN_FROM_AFAR {
      continue;
    }

    if kit.is_close() {
      let count = whole(height / DRUM).max(1);

      kit.boxed([BASE_SIDE, BASE_HEIGHT, BASE_SIDE], foot, &mossy);
      drums(
        &mut kit,
        foot,
        Vec3::Y * (height / real(count)),
        count,
        0.0,
        &stone,
      );
    } else {
      kit.drum(
        (PILLAR_FOOT, pillar_radius(height)),
        height,
        foot,
        PILLAR_SIDES,
        &stone,
      );
    }

    kit.collide(Collider::rect(
      x,
      z,
      BASE_SIDE / 2.0,
      BASE_SIDE / 2.0,
      FLOOR_HEIGHT + height,
    ));
  }

  let ((left, back, top), (right, ..)) = (PILLARS[0], PILLARS[1]);
  let lintel = [right - left + LINTEL_OVERHANG * 2.0, LINTEL.0, LINTEL.1];

  kit.boxed(
    lintel,
    Vec3::new((left + right) / 2.0, FLOOR_HEIGHT + top, back),
    &stone,
  );

  if kit.is_horizon() {
    return kit.finish();
  }

  // The fallen pillar: its drums lie on the floor where they rolled.
  let (x, z, turn) = FALLEN;
  let along = Vec3::X.turned_y(turn);
  let start = Vec3::new(x, FLOOR_HEIGHT + PILLAR_FOOT, z);

  drums(
    &mut kit,
    start,
    along * (DRUM + FALLEN_GAP),
    FALLEN_DRUMS,
    DRUM,
    &stone,
  );
  kit.collide(Collider {
    // A collider's length runs along its own z; a quarter turn more lays it along the drums.
    turn: turn + FRAC_PI_2,
    ..Collider::rect(
      (start + along * ((DRUM + FALLEN_GAP) * real(FALLEN_DRUMS) / 2.0)).x,
      (start + along * ((DRUM + FALLEN_GAP) * real(FALLEN_DRUMS) / 2.0)).z,
      PILLAR_FOOT,
      (DRUM + FALLEN_GAP) * real(FALLEN_DRUMS) / 2.0,
      FLOOR_HEIGHT + PILLAR_FOOT * 2.0,
    )
  });

  for (x, z, turn, size) in BLOCKS {
    let shape = block(size, size * BLOCK_SHAPE.0, size * BLOCK_SHAPE.1)
      .placed(&Frame::IDENTITY.turned_y(turn).moved(Vec3::new(x, 0.0, z)));

    kit.add(&shape, &mossy, Shading::Flat);
    kit.collide(Collider::round(x, z, size / 2.0, size * BLOCK_SHAPE.0));
  }

  let (width, height, thickness) = HEADSTONE;
  let arc = kit.detail().bands(HEADSTONE_ARC);
  let mut outline = vec![
    (-width / 2.0, -HEADSTONE_SET),
    (width / 2.0, -HEADSTONE_SET),
  ];

  for step in 0..=arc {
    let angle = PI * real(step) / real(arc);

    outline.push((
      angle.cos() * width / 2.0,
      height - width / 2.0 + angle.sin() * width / 2.0,
    ));
  }

  for (x, z, lean) in GRAVES {
    let frame = Frame::IDENTITY
      .turned_about(Vec3::Z, lean)
      .turned_y(lean * HEADSTONE_TWIST)
      .moved(Vec3::new(x, 0.0, z));
    let slab = prism(
      &outline,
      Vec3::Z * (-thickness / 2.0),
      Vec3::Z * (thickness / 2.0),
      Vec3::Y,
    );

    kit.add(
      &slab.placed(&frame),
      &rock_paint(FIELD_STONE),
      Shading::Flat,
    );
    kit.collide(Collider::rect(x, z, width / 2.0, thickness, height));
  }

  kit.finish()
}
