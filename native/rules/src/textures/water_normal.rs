//! The water's normal map: the tilt of its small waves. Mirrors `waterNormalPixel` in
//! `renderer/textures/noise-textures.js`.

use world::js_number::hypot3;
use world::noise::fbm;

use super::byte::byte_of;

/// Width and height of the water's normal map, in texels. Same value as
/// `WATER_NORMAL_TEXELS` in noise-textures.js.
pub const WATER_NORMAL_TEXELS: u32 = 256;

/// The broad waves: lattice cells across one repeat, octaves and seed. Same values as
/// `fbm(u, v, 5, 4, 211)` in `waveHeight`.
const BROAD: (f64, u32, f64) = (5.0, 4, 211.0);

/// The fine waves, likewise. Same values as `fbm(u, v, 19, 2, 307)` in `waveHeight`.
const FINE: (f64, u32, f64) = (19.0, 2, 307.0);

/// How much the fine waves count beside the broad ones. Same value as the `0.5` in
/// `waveHeight`.
const FINE_SHARE: f64 = 0.5;

/// How steep the waves are made: the height's difference across two texels is multiplied
/// by this to give the slope. Same value as the `9` in `waterNormalPixel`.
const STEEPNESS: f64 = 9.0;

/// A normal's part from -1 to 1 is stored as this plus this times the part, 0–1. Same
/// value as the `0.5`s in `waterNormalPixel`.
const HALF: f64 = 0.5;

/// Height of the small waves at a point of the pattern, in repeats across and down.
/// Mirrors `waveHeight`.
fn wave_height(u: f64, v: f64) -> f64 {
  fbm(u, v, BROAD.0, BROAD.1, BROAD.2) + FINE_SHARE * fbm(u, v, FINE.0, FINE.1, FINE.2)
}

/// One texel of the water's normal map: red, green and blue bytes holding the
/// tangent-space normal at `u` across and `v` down the texture as it is painted, each 0–1.
#[must_use]
pub fn water_normal_pixel(u: f64, v: f64) -> [u8; 3] {
  let step = 1.0 / f64::from(WATER_NORMAL_TEXELS);
  let dx = (wave_height(u + step, v) - wave_height(u - step, v)) * STEEPNESS;
  let dy = (wave_height(u, v + step) - wave_height(u, v - step)) * STEEPNESS;
  let length = hypot3(dx, dy, 1.0);

  [
    byte_of(HALF - HALF * dx / length),
    byte_of(HALF - HALF * dy / length),
    byte_of(HALF + HALF / length),
  ]
}
