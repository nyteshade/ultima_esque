//! A fenced vegetable plot.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::{real, whole};
use crate::shape::{cone, prism};

use crate::landmark::kit::{Kit, THIN_SIDES};
use crate::landmark::palette::{EARTH, POST_BROWN, RAIL_BROWN};

/// How far apart the rows are, in metres. Same value as in
/// `renderer/interiors/yard/plot.js`: room to hoe between them.
const ROW: f64 = 0.9;

/// Height of the bed and of a row's ridge above it, in metres. The bed is from plot.js.
const BED: (f64, f64) = (0.1, 0.1);

/// Half the width of a row's ridge at its foot, in metres.
const RIDGE: f64 = 0.28;

/// How far in from the plot's ends the planting starts, in metres. Same value as in
/// plot.js.
const MARGIN: f64 = 0.4;

/// How far short of the plot's far end the planting stops, in metres. Same value as in
/// plot.js.
const END_GAP: f64 = 0.2;

/// Every third row is of tall plants. Same value as in plot.js.
const ROW_KINDS: usize = 3;

/// How far a cabbage is out of round, as a share.
const CABBAGE_LUMPINESS: f64 = 0.15;

/// Seeds set aside for each row's cabbages, so no two rows share a shape.
const ROW_SEEDS: usize = 64;

/// Spacing of the cabbages and of the tall plants along a row, in metres. Same values
/// as in plot.js.
const SPACING: (f64, f64) = (0.7, 0.5);

/// Radius of a cabbage, in metres. Same value as in plot.js.
const CABBAGE: f64 = 0.2;

/// How squat a cabbage is. Same value as in plot.js.
const CABBAGE_SQUAT: f64 = 0.7;

/// Radius and height of a tall plant (a bean on its pole, a leek), in metres. Same
/// values as in plot.js.
const TALL: (f64, f64) = (0.12, 0.7);

/// Colours of the cabbages, row by row in turn. Same values as in plot.js.
const CABBAGES: [[u8; 3]; 2] = [[0x6f, 0xa0, 0x5a], [0x8a, 0xb0, 0x5a]];

/// Colour of the tall plants. Same value as in plot.js.
const TALL_GREEN: [u8; 3] = [0x4f, 0x8a, 0x3c];

/// Height of the wattle fence, in metres: knee height, to keep hens and rabbits out.
const WATTLE: f64 = 0.55;

/// Spacing of the fence's stakes, in metres: a wattle hurdle's sails stand a foot and a
/// half apart.
const STAKE_SPACING: f64 = 0.5;

/// Radius of a stake, in metres.
const STAKE: f64 = 0.025;

/// Heights of the three woven bands, as shares of the fence's height.
const WEAVE: [f64; 3] = [0.25, 0.55, 0.85];

/// Height and thickness of a woven band, in metres.
const BAND: (f64, f64) = (0.12, 0.03);

/// Sides of a tall plant. Same value as in plot.js.
const TALL_SIDES: usize = 5;

/// Builds a plot `width` by `depth` metres.
pub(super) fn build(width: f64, depth: f64, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let earth = Paint::new(EARTH, Surface::Earth);
  let (half_width, half_depth) = (width / 2.0, depth / 2.0);
  let rows = whole(depth / ROW).max(2);

  kit.collide(Collider::rect(0.0, 0.0, half_width, half_depth, WATTLE));
  kit.boxed(
    [width - STAKE * 2.0, BED.0, depth - STAKE * 2.0],
    Vec3::ZERO,
    &earth,
  );

  if kit.is_horizon() {
    return kit.finish();
  }

  let band = Paint::new(RAIL_BROWN, Surface::Wood);

  // The wattle: woven bands between the corners, round all four sides.
  // The fence's corners stand inside the plot's size by its own thickness.
  let inset = BAND.1 / 2.0 + STAKE * 2.0;
  let (east, south) = (half_width - inset, half_depth - inset);

  for (from, to) in [
    (Vec3::new(-east, 0.0, -south), Vec3::new(east, 0.0, -south)),
    (Vec3::new(east, 0.0, -south), Vec3::new(east, 0.0, south)),
    (Vec3::new(east, 0.0, south), Vec3::new(-east, 0.0, south)),
    (Vec3::new(-east, 0.0, south), Vec3::new(-east, 0.0, -south)),
  ] {
    let inward = (to - from).unit_or(Vec3::X).cross(Vec3::Y) * (BAND.1 / 2.0 + STAKE);
    let levels = if kit.is_close() { WEAVE.len() } else { 1 };

    for share in WEAVE.into_iter().take(levels) {
      let lift = Vec3::Y * (WATTLE * if levels == 1 { 0.5 } else { share });
      let tall = if levels == 1 { WATTLE } else { BAND.0 };

      kit.beam(
        from + inward + lift,
        to + inward + lift,
        BAND.1,
        tall,
        &band,
      );
    }

    if kit.is_close() {
      let stakes = whole((to - from).length() / STAKE_SPACING).max(1);

      for stake in 0..stakes {
        let foot = from.lerp(to, real(stake) / real(stakes)) + inward;

        kit.drum(
          (STAKE, STAKE),
          WATTLE,
          foot,
          THIN_SIDES,
          &Paint::new(POST_BROWN, Surface::Bark),
        );
      }
    }
  }

  for row in 0..rows {
    let z = -half_depth + (real(row) + 0.5) * depth / real(rows);
    let tall = row % ROW_KINDS == 1;
    let ridge = [(-RIDGE, 0.0), (RIDGE, 0.0), (0.0, BED.1)];
    let reach = half_width - MARGIN / 2.0;

    kit.add(
      &prism(
        &ridge,
        Vec3::new(-reach, BED.0, z),
        Vec3::new(reach, BED.0, z),
        Vec3::Y,
      ),
      &earth,
      Shading::Flat,
    );

    let spacing = if tall { SPACING.1 } else { SPACING.0 } * detail.spread().sqrt();
    let plants = whole((width - MARGIN - END_GAP) / spacing);

    for plant in 0..plants {
      let foot = Vec3::new(
        -half_width + MARGIN + real(plant) * spacing,
        BED.0 + BED.1 / 2.0,
        z,
      );

      if tall {
        let shape = cone(TALL.0, TALL.1, TALL_SIDES).moved(foot);

        kit.add(
          &shape,
          &Paint::new(TALL_GREEN, Surface::Leaf),
          Shading::Soft,
        );
      } else {
        let frame = Frame::IDENTITY
          .scaled(Vec3::new(1.0, CABBAGE_SQUAT, 1.0))
          .moved(foot + Vec3::Y * (CABBAGE * CABBAGE_SQUAT / 2.0));
        let seed = u32::try_from(row * ROW_SEEDS + plant).unwrap_or(0);

        kit.rock(
          CABBAGE,
          1,
          CABBAGE_LUMPINESS,
          seed,
          &frame,
          &Paint::new(CABBAGES[row % CABBAGES.len()], Surface::Leaf),
        );
      }
    }
  }

  kit.finish()
}
