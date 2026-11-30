//! One small stand of wildflowers: how many stems, where each stands, how tall it is and
//! how large its head. Mirrors `renderer/grass/flower-clump-shape.js`.

use std::f64::consts::PI;

use world::js_number::{cos, sin};
use world::rng::Mulberry32;

use super::clump_shape::ClumpShape;

/// Flowers in one stand. Same value as `FLOWERS` in flower-clump-shape.js.
pub const FLOWERS: u32 = 5;

/// Seed of the stand: every stand of flowers in the world is a copy of this one. Same
/// value as `FLOWER_SEED`.
pub const FLOWER_SEED: u32 = 1_234_567;

/// How far a stem is from the middle of the stand, in meters: from this, by up to
/// [`STEM_SPREAD`]. Same values as `STEM_NEAR` and `STEM_SPREAD`.
const STEM_NEAR: f64 = 0.06;
/// See [`STEM_NEAR`].
const STEM_SPREAD: f64 = 0.22;

/// How tall a stem is, in meters: from this, by up to [`STEM_RANGE`]. Same values as
/// `STEM_SHORTEST` and `STEM_RANGE`.
const STEM_SHORTEST: f64 = 0.3;
/// See [`STEM_SHORTEST`].
const STEM_RANGE: f64 = 0.25;

/// Half the width of a flower head, in meters: from this, by up to [`HEAD_RANGE`]. Same
/// values as `HEAD_SMALLEST` and `HEAD_RANGE`.
const HEAD_SMALLEST: f64 = 0.05;
/// See [`HEAD_SMALLEST`].
const HEAD_RANGE: f64 = 0.03;

/// Half the width of a stem at the ground, in meters. Same value as `STEM_HALF_WIDTH`.
const STEM_HALF_WIDTH: f64 = 0.012;

/// A head is a ring of [`PETALS`] petals round the top of its stem, each a small kite
/// cupped up from the middle: its tip [`PETAL_OUT`] head sizes out and [`PETAL_UP`] up from
/// the stem's top, its widest [`PETAL_WIDEST`] of the way to the tip and
/// [`PETAL_HALF_WIDTH`] head sizes to each side there. Two crossed cards read as little
/// flags on their stems. Same values as `PETALS` and its kin.
const PETALS: u32 = 6;
/// See [`PETALS`].
const PETAL_OUT: f64 = 0.82;
/// See [`PETALS`].
const PETAL_UP: f64 = 0.57;
/// See [`PETALS`].
const PETAL_WIDEST: f64 = 0.45;
/// See [`PETALS`].
const PETAL_HALF_WIDTH: f64 = 0.3;

/// How light a stem is: dark, so the clump's tint leaves it looking like a stem. Same
/// value as `STEM_LIGHT`.
const STEM_LIGHT: f64 = 0.22;

/// How light the upper petals are: lighter than white, so the tint alone decides their
/// colour. Same value as `UPPER_LIGHT`.
const UPPER_LIGHT: f64 = 1.25;

/// How light the lower petals are. Same value as `LOWER_LIGHT`.
const LOWER_LIGHT: f64 = 1.0;

/// A full turn is this many half turns. Same value as the `* 2` in `flowerClumpShape`.
const HALF_TURNS: f64 = 2.0;

/// Adds one triangle to a shape, once facing each way so that both faces are drawn.
fn triangle(shape: &mut ClumpShape, corners: [[f64; 3]; 3], light: f64) {
  for place in corners.into_iter().chain(corners.into_iter().rev()) {
    shape.corner(place, light);
  }
}

/// Works out one small stand of wildflowers, with its roots at height 0:
/// `flowerClumpShape`. A few thin stems, each topped by a flower head of a ring of petals.
#[must_use]
pub fn flower_clump_shape() -> ClumpShape {
  let mut rng = Mulberry32::new(FLOWER_SEED);
  let mut shape = ClumpShape::new();

  for _ in 0..FLOWERS {
    let turn = rng.next_f64() * PI * HALF_TURNS;
    let reach = STEM_NEAR + STEM_SPREAD * rng.next_f64();
    let x = cos(turn) * reach;
    let z = sin(turn) * reach;
    let height = STEM_SHORTEST + STEM_RANGE * rng.next_f64();
    let head = HEAD_SMALLEST + HEAD_RANGE * rng.next_f64();

    triangle(
      &mut shape,
      [
        [x - STEM_HALF_WIDTH, 0.0, z],
        [x + STEM_HALF_WIDTH, 0.0, z],
        [x, height, z],
      ],
      STEM_LIGHT,
    );

    // The ring is turned by the stem's own turn, so each stand's heads differ.
    for petal in 0..PETALS {
      let way = turn + f64::from(petal) / f64::from(PETALS) * PI * HALF_TURNS;
      let out_x = cos(way) * head;
      let out_z = sin(way) * head;
      let middle = [x, height, z];
      let tip = [
        x + out_x * PETAL_OUT,
        height + head * PETAL_UP,
        z + out_z * PETAL_OUT,
      ];
      let widest = [
        x + out_x * PETAL_OUT * PETAL_WIDEST,
        height + head * PETAL_UP * PETAL_WIDEST,
        z + out_z * PETAL_OUT * PETAL_WIDEST,
      ];
      let left = [
        widest[0] - out_z * PETAL_HALF_WIDTH,
        widest[1],
        widest[2] + out_x * PETAL_HALF_WIDTH,
      ];
      let right = [
        widest[0] + out_z * PETAL_HALF_WIDTH,
        widest[1],
        widest[2] - out_x * PETAL_HALF_WIDTH,
      ];

      // Folded along its midrib: one half lit more than the other.
      triangle(&mut shape, [middle, left, tip], UPPER_LIGHT);
      triangle(&mut shape, [middle, tip, right], LOWER_LIGHT);
    }
  }

  shape
}
