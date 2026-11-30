//! One clump of grass blades: how many blades, where each is rooted, how tall it stands,
//! how far it leans and how light it is from root to tip. Mirrors
//! `renderer/grass/blade-clump-shape.js`.

use std::f64::consts::PI;

use world::js_number::{cos, sin};
use world::rng::Mulberry32;

use super::clump_shape::ClumpShape;

/// Height of the tallest blade in a clump before scaling, in meters. Same value as
/// `BLADE_HEIGHT` in blade-clump-shape.js.
pub const BLADE_HEIGHT: f64 = 0.55;

/// Blades in one clump: fourteen, each narrow, where eight broad ones read as cut card up
/// close. Same value as `BLADES`.
pub const BLADES: u32 = 14;

/// Width of a blade at its root, in meters: 4 cm, a broad blade of meadow grass with the
/// blades beside it it hides, where 7.5 cm was a leaf, not a blade. Same value as
/// `BLADE_WIDTH`.
pub const BLADE_WIDTH: f64 = 0.04;

/// Seed of the clump: every clump of grass in the world is a copy of this one. Same value
/// as `BLADE_SEED`.
pub const BLADE_SEED: u32 = 8_675_309;

/// How far a blade's root is from the middle of the clump, in meters: from this, by up to
/// [`ROOT_SPREAD`]. Same values as `ROOT_NEAR` and `ROOT_SPREAD`.
const ROOT_NEAR: f64 = 0.04;
/// See [`ROOT_NEAR`].
const ROOT_SPREAD: f64 = 0.2;

/// A blade's height as a share of [`BLADE_HEIGHT`]: from this, by up to [`HEIGHT_RANGE`].
/// Same values as `SHORTEST` and `HEIGHT_RANGE`.
const SHORTEST: f64 = 0.55;
/// See [`SHORTEST`].
const HEIGHT_RANGE: f64 = 0.45;

/// How far a blade's tip leans out, as a share of its height: from this, by up to
/// [`LEAN_RANGE`]. Same values as `LEAN_LEAST` and `LEAN_RANGE`.
const LEAN_LEAST: f64 = 0.2;
/// See [`LEAN_LEAST`].
const LEAN_RANGE: f64 = 0.3;

/// How far up a blade its middle corners are, 0 at the root and 1 at the tip. Same value
/// as `MIDDLE`.
const MIDDLE: f64 = 0.55;

/// A blade narrows toward its tip: its width falls by this share of itself over its
/// height. Same value as `TAPER`.
const TAPER: f64 = 0.75;

/// How light a blade is at its root, and by how much lighter at its tip. Same values as
/// `ROOT_LIGHT` and `LIGHT_RANGE`.
const ROOT_LIGHT: f64 = 0.38;
/// See [`ROOT_LIGHT`].
const LIGHT_RANGE: f64 = 0.72;

/// How light a whole blade is beside the others: from this, by up to [`TONE_RANGE`]. Same
/// values as `TONE_LEAST` and `TONE_RANGE`.
const TONE_LEAST: f64 = 0.85;
/// See [`TONE_LEAST`].
const TONE_RANGE: f64 = 0.3;

/// A blade's width is this many half widths, and a full turn this many half turns. Same
/// value as the `/ 2` and the `* 2` in `bladeClumpShape`.
const HALVES: f64 = 2.0;

/// Works out one clump of grass blades, with its roots at height 0: `bladeClumpShape`.
/// Each blade is a narrow, curved strip of three triangles, given once facing each way so
/// that both faces are drawn.
#[must_use]
pub fn blade_clump_shape() -> ClumpShape {
  let mut rng = Mulberry32::new(BLADE_SEED);
  let mut shape = ClumpShape::new();

  for blade in 0..BLADES {
    let turn = (f64::from(blade) + rng.next_f64()) / f64::from(BLADES) * PI * HALVES;
    let spread = ROOT_NEAR + ROOT_SPREAD * rng.next_f64();
    let height = BLADE_HEIGHT * (SHORTEST + HEIGHT_RANGE * rng.next_f64());
    let lean = height * (LEAN_LEAST + LEAN_RANGE * rng.next_f64());
    let tone = TONE_LEAST + TONE_RANGE * rng.next_f64();
    let dir_x = cos(turn);
    let dir_z = sin(turn);
    let root_x = dir_x * spread;
    let root_z = dir_z * spread;
    let half = BLADE_WIDTH / HALVES;
    // A corner `t` of the way up the blade, on its left (-1), its right (1) or its
    // midline (0), and how light it is there.
    let point = |t: f64, side: f64| {
      (
        [
          root_x + dir_x * lean * t * t - dir_z * half * side * (1.0 - TAPER * t),
          height * t,
          root_z + dir_z * lean * t * t + dir_x * half * side * (1.0 - TAPER * t),
        ],
        (ROOT_LIGHT + LIGHT_RANGE * t) * tone,
      )
    };
    let root_left = point(0.0, -1.0);
    let root_right = point(0.0, 1.0);
    let mid_left = point(MIDDLE, -1.0);
    let mid_right = point(MIDDLE, 1.0);
    let tip = point(1.0, 0.0);
    let front = [
      root_left, root_right, mid_right, root_left, mid_right, mid_left, mid_left, mid_right, tip,
    ];

    for (place, light) in front.into_iter().chain(front.into_iter().rev()) {
      shape.corner(place, light);
    }
  }

  shape
}
