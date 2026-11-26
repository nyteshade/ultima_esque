//! The ground's grain. Mirrors `groundDetailPixel` in
//! `renderer/textures/noise-textures.js`.

use world::js_number::min;
use world::noise::fbm;

use super::byte::byte_of;

/// Width and height of the ground's grain texture, in texels. Same value as
/// `GROUND_DETAIL_TEXELS` in noise-textures.js.
pub const GROUND_DETAIL_TEXELS: u32 = 256;

/// The coarse grain: lattice cells across one repeat, octaves and seed. Same values as
/// `fbm(u, v, 6, 3, 41)` in `groundDetailPixel`.
const COARSE: (f64, u32, f64) = (6.0, 3, 41.0);

/// The fine grain, likewise. Same values as `fbm(u, v, 48, 2, 97)`.
const FINE: (f64, u32, f64) = (48.0, 2, 97.0);

/// The gray of the ground's grain where it has no grain, 0–1: the grain moves it up and
/// down from here. Same value as `GROUND_DETAIL_BASE` in noise-textures.js.
pub const GROUND_DETAIL_BASE: f64 = 0.86;

/// How much the coarse and the fine grain each move the gray. Same values as the `0.1` and
/// the `0.07` in `GROUND_DETAIL_BASE + 0.1 * coarse + 0.07 * fine`.
const COARSE_SHARE: f64 = 0.1;
/// See [`COARSE_SHARE`].
const FINE_SHARE: f64 = 0.07;

/// One texel of the ground's grain: the gray, 0–255, at `u` across and `v` down the
/// texture as it is painted, each 0–1. About 0.72 to 1 of full brightness.
#[must_use]
pub fn ground_detail_pixel(u: f64, v: f64) -> u8 {
  let coarse = fbm(u, v, COARSE.0, COARSE.1, COARSE.2);
  let fine = fbm(u, v, FINE.0, FINE.1, FINE.2);

  byte_of(min(
    1.0,
    GROUND_DETAIL_BASE + COARSE_SHARE * coarse + FINE_SHARE * fine,
  ))
}
