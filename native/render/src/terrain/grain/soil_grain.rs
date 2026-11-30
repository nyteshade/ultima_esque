//! The soil's grain. Mirrors the painter of `createSoilTexture` in
//! `renderer/textures/noise-textures.js`.

use world::noise::{fbm, smoothstep};

use super::gray_byte::gray_byte;

/// Width and height of the soil's grain texture, in texels. Same value as the `256` of
/// `createSoilTexture`.
pub const SOIL_GRAIN_TEXELS: u32 = 256;

/// The clods' noise: lattice cells across one repeat, octaves and seed. Same values as
/// `fbm(u, v, 14, 3, 1501)`.
const CLOD_NOISE: (f64, u32, f64) = (14.0, 3, 1501.0);

/// The litter's noise, likewise. Same values as `fbm(u, v, 46, 2, 1511)`.
const LITTER_NOISE: (f64, u32, f64) = (46.0, 2, 1511.0);

/// Where the litter's noise rises from the first to the second, the soil darkens by the
/// third of its brightness, smoothly: a band, not one value, so that seen up close the
/// litter's edge is soft and not a stair of texels. Same values as
/// `1 - 0.18 * smoothstep(0.19, 0.31, …)`.
const LITTER: (f64, f64, f64) = (0.19, 0.31, 0.18);

/// The soil's gray with nothing on it, then how much the clods move it. Same values as
/// `0.84 + 0.14 * clods`.
const SOIL: (f64, f64) = (0.84, 0.14);

/// One texel of the soil's grain: the gray, 0–255, at `u` across and `v` down the texture
/// as it is painted, each 0–1. Clods and litter, darker and rougher than grass: about 0.6
/// to 1 of full brightness. Nothing in it but sums and products, so it is the JavaScript's
/// to the last bit.
#[must_use]
pub fn soil_grain_pixel(u: f64, v: f64) -> u8 {
  let clods = fbm(u, v, CLOD_NOISE.0, CLOD_NOISE.1, CLOD_NOISE.2);
  let litter = 1.0
    - LITTER.2
      * smoothstep(
        LITTER.0,
        LITTER.1,
        fbm(u, v, LITTER_NOISE.0, LITTER_NOISE.1, LITTER_NOISE.2),
      );

  gray_byte((SOIL.0 + SOIL.1 * clods) * litter)
}
