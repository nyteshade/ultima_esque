//! The sand's grain. Mirrors the painter of `createSandTexture` in
//! `renderer/textures/noise-textures.js`.

use std::f64::consts::PI;

use world::js_number::sin;
use world::noise::fbm;

use super::gray_byte::gray_byte;

/// Width and height of the sand's grain texture, in texels. Same value as the `256` of
/// `createSandTexture`.
pub const SAND_GRAIN_TEXELS: u32 = 256;

/// The wandering of the ripples: how far it moves them, in repeats of the texture, then
/// the lattice cells across one repeat, the octaves and the seed. Same values as
/// `0.08 * fbm(u, v, 4, 2, 1401)`.
const DRIFT: (f64, f64, u32, f64) = (0.08, 4.0, 2, 1401.0);

/// The ripples lean this far across the texture for each repeat down it. Same value as
/// the `2 / 7` of `u + v * (2 / 7) + drift`. Two sevenths, so that one repeat down moves the
/// ripples four whole waves and the texture meets itself with no line.
const LEAN: f64 = 2.0 / 7.0;

/// Wind ripples across one repeat. Same value as the `14` of `ripple`.
const RIPPLES: f64 = 14.0;

/// The fine grain's noise: lattice cells, octaves and seed. Same values as
/// `fbm(u, v, 64, 1, 1409)`.
const GRAIN_NOISE: (f64, u32, f64) = (64.0, 1, 1409.0);

/// The sand's gray with nothing on it, then how much the ripples and the grain each move
/// it. Same values as `0.9 + 0.05 * ripple + 0.05 * grain`.
const SAND: (f64, f64, f64) = (0.9, 0.05, 0.05);

/// One texel of the sand's grain: the gray, 0–255, at `u` across and `v` down the texture
/// as it is painted, each 0–1. Long wind ripples with fine grain over them, about 0.8 to 1
/// of full brightness.
///
/// The JavaScript goes through `Math.sin`, so a texel can differ from it by one step where
/// the gray falls on a half.
#[must_use]
pub fn sand_grain_pixel(u: f64, v: f64) -> u8 {
  let drift = DRIFT.0 * fbm(u, v, DRIFT.1, DRIFT.2, DRIFT.3);
  let ripple = sin((u + v * LEAN + drift) * PI * 2.0 * RIPPLES);
  let grain = fbm(u, v, GRAIN_NOISE.0, GRAIN_NOISE.1, GRAIN_NOISE.2);

  gray_byte(SAND.0 + SAND.1 * ripple + SAND.2 * grain)
}
