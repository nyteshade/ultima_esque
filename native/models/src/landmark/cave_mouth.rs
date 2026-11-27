//! A cave's mouth: an outcrop of rock with a dark way in under a leaning slab.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, MarkerKind, Model};

use super::kit::{Chance, Kit, rock_paint};

/// One rock of the outcrop: where its middle is (x, y, z), its radius, and how it is
/// stretched along x and y, all in metres or as shares.
type Rock = (Vec3, f64, f64, f64);

/// The rocks the outcrop is piled from. Radii and stretches from
/// `renderer/models/landmarks/cave.js`; the great dome is moved 1.2 m back from where
/// cave.js has it and the door rocks 0.3 m wider apart, so that the two door rocks and the slab stand clear of it and the way
/// in is a real recess and not a dark ball stuck on a hillside. In order: the dome, its
/// two shoulders, the two door rocks, the leaning slab.
const ROCKS: [Rock; 6] = [
  (Vec3::new(0.0, 1.5, -1.2), 3.8, 1.0, 0.95),
  (Vec3::new(2.9, 0.9, -1.6), 2.4, 1.0, 1.0),
  (Vec3::new(-3.0, 0.8, -0.4), 2.0, 1.0, 0.8),
  (Vec3::new(-2.35, 1.1, 2.7), 1.5, 0.75, 1.3),
  (Vec3::new(2.3, 1.0, 2.8), 1.4, 0.75, 1.25),
  (Vec3::new(0.0, 3.0, 2.5), 2.0, 1.45, 0.4),
];

/// The colours of the rocks, in the order of [`ROCKS`]. Same values as in cave.js.
const ROCK_COLORS: [[u8; 3]; 6] = [
  [0x77, 0x72, 0x6a],
  [0x6b, 0x66, 0x5f],
  [0x7d, 0x77, 0x6e],
  [0x6f, 0x6a, 0x62],
  [0x74, 0x6f, 0x66],
  [0x69, 0x64, 0x5d],
];

/// How many of [`ROCKS`] are solid to a walker at the ground: all but the slab, which
/// is overhead.
const GROUNDED: usize = 5;

/// Scree spilled in front of the mouth: x, z and radius in metres. Same values as
/// `scree` in cave.js.
const SCREE: [(f64, f64, f64); 5] = [
  (-2.2, 4.4, 0.45),
  (1.9, 4.9, 0.35),
  (0.4, 5.4, 0.28),
  (-3.4, 3.2, 0.5),
  (3.3, 3.6, 0.4),
];

/// Colour of the scree. Same value as in cave.js.
const SCREE_COLOR: [u8; 3] = [0x7a, 0x75, 0x6c];

/// How squat a piece of scree is, as height over width. Same value as in cave.js.
const SCREE_SQUAT: f64 = 0.7;

/// The dark of the way in: where its middle is and its radius, in metres. It fills the
/// back of the recess between the door rocks, a metre behind their fronts and clear of
/// the dome's own face, and stands
/// 2.4 m high: a mouth to walk into without stooping.
const DARK: (Vec3, f64) = (Vec3::new(0.0, 1.0, 2.45), 1.4);

/// How the dark is stretched: narrow, tall, and flattened front to back so it lines the
/// recess instead of bulging out of it.
const DARK_STRETCH: Vec3 = Vec3::new(1.1, 1.15, 0.5);

/// Colour of the dark. Same value as the mouth in cave.js.
const DARK_COLOR: [u8; 3] = [0x0d, 0x0b, 0x09];

/// How lumpy the rocks are, as a share of their radius. Same value as `rough` in
/// cave.js.
const LUMPINESS: f64 = 0.22;

/// How many times a rock's surface is cut finer up close: 3 gives 1,280 faces a rock.
const CUTS: u32 = 3;

/// Where someone going in stands, in metres south of the outcrop's middle: on the sill
/// of the recess, between the door rocks.
const SILL: f64 = 3.3;

/// Seed of the rocks' shapes. Any fixed number serves.
const SEED: u32 = 2_203;

/// The share of a rock's radius that blocks a walker: its lumps and its curve leave the
/// foot of it narrower than its widest.
const FOOT_SHARE: f64 = 0.85;

/// How deep a rock of the outcrop is bedded before it is pressed flat, in metres, and
/// how far apart its beds weather into ledges.
const BEDDING: (f64, f64) = (0.6, 0.55);

/// The two masses the outcrop is on the horizon: the middle of each, the radius of
/// the round mass it stands for and its stretch along x, y and z, in metres. (The kit
/// draws a coarse lump as wide as the round it stands for; these were 4.1 and 2.3 when
/// it drew the lump's corners on that round and its faces a seventh inside it.)
const HORIZON: [(Vec3, f64, Vec3); 2] = [
  (Vec3::new(0.0, 1.2, -1.2), 3.6, Vec3::new(1.4, 0.95, 1.0)),
  (Vec3::new(0.0, 1.6, 3.1), 2.0, Vec3::new(1.8, 1.25, 0.85)),
];

/// The talus: how many stones lie in it up close, how near the outcrop's middle and
/// how far out they lie, and the radius of an average one, in metres.
const TALUS: (usize, f64, f64, f64) = (70, 3.6, 5.2, 0.16);

/// The growth at the rock's foot: how many fronds and blades up close, and a frond's
/// height and width in metres.
const GROWTH: (usize, f64, f64) = (1_100, 0.45, 0.035);

/// Colour of ferns and rank grass in shade.
const FERN_GREEN: [u8; 3] = [0x4a, 0x70, 0x3a];

/// Builds the cave's mouth, facing south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let mut seed = SEED;

  kit.mark(MarkerKind::Entrance, Vec3::new(0.0, 0.0, SILL));

  for (at, ((middle, radius, wide, tall), color)) in ROCKS.into_iter().zip(ROCK_COLORS).enumerate()
  {
    let frame = Frame::IDENTITY
      .scaled(Vec3::new(wide, tall, 1.0))
      .moved(middle);

    seed += 1;

    if at < GROUNDED {
      let foot = radius * FOOT_SHARE;

      kit.collide(Collider::round(
        middle.x,
        middle.z,
        foot * wide.min(1.0),
        middle.y + foot * tall,
      ));
    }

    if !kit.is_horizon() {
      kit.bedrock(
        radius,
        CUTS,
        LUMPINESS,
        seed,
        &frame,
        BEDDING,
        &rock_paint(color),
      );
    }
  }

  if kit.is_horizon() {
    // From the horizon the outcrop is two masses: the dome with its shoulders, and
    // the mouth's jambs with the slab over them.
    for (number, (middle, radius, stretch)) in HORIZON.into_iter().enumerate() {
      let frame = Frame::IDENTITY.scaled(stretch).moved(middle);

      kit.bedrock(
        radius,
        CUTS,
        LUMPINESS / 2.0,
        SEED + u32::try_from(number).unwrap_or(0),
        &frame,
        BEDDING,
        &rock_paint(ROCK_COLORS[number]),
      );
    }

    return kit.finish();
  }

  let (middle, radius) = DARK;
  let frame = Frame::IDENTITY.scaled(DARK_STRETCH).moved(middle);

  kit.rock(
    radius,
    CUTS - 1,
    0.0,
    seed,
    &frame,
    &Paint::new(DARK_COLOR, Surface::Plain),
  );

  for (x, z, radius) in SCREE {
    let frame = Frame::IDENTITY
      .scaled(Vec3::new(1.0, SCREE_SQUAT, 1.0))
      .moved(Vec3::new(x, radius * SCREE_SQUAT / 2.0, z));

    seed += 1;
    kit.rock(
      radius,
      CUTS - 1,
      LUMPINESS,
      seed,
      &frame,
      &rock_paint(SCREE_COLOR),
    );
    kit.collide(Collider::round(
      x,
      z,
      radius * FOOT_SHARE,
      radius * SCREE_SQUAT,
    ));
  }

  if !kit.is_close() {
    return kit.finish();
  }

  // The talus: frost-split stones lying in a fan below the mouth and against the
  // outcrop's foot, the small ones farthest out.
  let mut chance = Chance::new(SEED, 1);

  for _ in 0..kit.detail().count(TALUS.0 * 16).min(TALUS.0 * 2) {
    let turn = chance.between(-1.9, 1.9);
    let out = chance.between(TALUS.1, TALUS.2);
    let size = TALUS.3 * (1.6 - (out - TALUS.1) / (TALUS.2 - TALUS.1)) * chance.between(0.5, 1.1);
    let frame = Frame::IDENTITY
      .scaled(Vec3::new(1.0, 0.65, chance.between(0.7, 1.0)))
      .turned_y(chance.angle())
      .moved(Vec3::new(
        turn.sin() * out,
        size * 0.25,
        turn.cos() * out * 0.75 + 1.0,
      ));

    kit.rock(
      size,
      2,
      0.3,
      chance.seed(),
      &frame,
      &rock_paint(SCREE_COLOR).toned(chance.tone(0.12)),
    );
  }

  // Ferns and rank grass in the damp at the rock's foot.
  kit.blades(
    GROWTH.0,
    (GROWTH.1, GROWTH.2),
    |chance| {
      let turn = chance.between(-2.2, 2.2);
      let out = chance.between(TALUS.1 * 0.9, TALUS.2);

      Vec3::new(turn.sin() * out, 0.0, turn.cos() * out * 0.75 + 1.0)
    },
    &Paint::new(FERN_GREEN, Surface::Leaf).blown(crate::mesh::Wind::Even(0.4)),
    SEED,
  );
  kit.finish()
}
