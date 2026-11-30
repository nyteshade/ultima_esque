//! The rock's grain. Mirrors the painter of `createRockTexture` in
//! `renderer/textures/noise-textures.js`.

use std::f64::consts::PI;

use world::js_number::{max, pow, sin};
use world::noise::fbm;

use super::gray_byte::gray_byte;

/// Width and height of the rock's grain texture, in texels. Same value as the `256` of
/// `createRockTexture`.
pub const ROCK_GRAIN_TEXELS: u32 = 256;

/// The folding of the strata: how far it moves them, in repeats of the texture, then the
/// lattice cells across one repeat, the octaves and the seed. Same values as
/// `0.12 * fbm(u, v, 3, 3, 1301)`.
const FOLD: (f64, f64, u32, f64) = (0.12, 3.0, 3, 1301.0);

/// The strata lean this far down the texture for each repeat across it. Same value as the
/// `1 / 3` of `v + u * (1 / 3) + fold`. A third, so that one repeat across moves the strata
/// three whole bands and the ledges one, and the texture meets itself with no line.
const LEAN: f64 = 1.0 / 3.0;

/// Bands of harder and softer stone down one repeat. Same value as the `9` of `strata`.
const STRATA: f64 = 9.0;

/// Where the noise of the cracks is nearer nothing than the first, the stone is the
/// second of its brightness. Same values as `Math.abs(…) < 0.02 ? 0.8 : 1`.
const CRACK: (f64, f64) = (0.02, 0.8);

/// The cracks' noise: lattice cells, octaves and seed. Same values as
/// `fbm(u, v, 7, 3, 1307)`.
const CRACK_NOISE: (f64, u32, f64) = (7.0, 3, 1307.0);

/// The grit's noise, likewise. Same values as `fbm(u, v, 40, 2, 1319)`.
const GRIT_NOISE: (f64, u32, f64) = (40.0, 2, 1319.0);

/// Shadowed ledges down one repeat, how far along its wave the first starts, in radians,
/// and the power that narrows each to a line. Same values as the `3`, the `1.3` and the
/// `** 6` of `ledge`.
const LEDGE: (f64, f64, f64) = (3.0, 1.3, 6.0);

/// The stone's gray with nothing on it, then how much the strata, the grit and the ledges
/// each move it. Same values as `0.78 + 0.13 * strata + 0.13 * grit - 0.2 * ledge`.
const STONE: (f64, f64, f64, f64) = (0.78, 0.13, 0.13, 0.2);

/// One texel of the rock's grain: the gray, 0–255, at `u` across and `v` down the texture
/// as it is painted, each 0–1. Tilted strata of harder and softer stone, broken by cracks
/// and speckled with grit, about 0.55 to 1 of full brightness.
///
/// The JavaScript goes through `Math.sin` and `**`, so a texel can differ from it by one
/// step where the gray falls on a half.
#[must_use]
pub fn rock_grain_pixel(u: f64, v: f64) -> u8 {
  let fold = FOLD.0 * fbm(u, v, FOLD.1, FOLD.2, FOLD.3);
  let down = v + u * LEAN + fold;
  let strata = sin(down * PI * 2.0 * STRATA);
  let crack = if fbm(u, v, CRACK_NOISE.0, CRACK_NOISE.1, CRACK_NOISE.2).abs() < CRACK.0 {
    CRACK.1
  } else {
    1.0
  };
  let grit = fbm(u, v, GRIT_NOISE.0, GRIT_NOISE.1, GRIT_NOISE.2);
  let ledge = pow(max(0.0, sin(down * PI * 2.0 * LEDGE.0 + LEDGE.1)), LEDGE.2);
  let stone = STONE.0 + STONE.1 * strata + STONE.2 * grit - STONE.3 * ledge;

  gray_byte(stone * crack)
}
