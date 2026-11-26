//! The map of broken cloud seen from below. Mirrors `cloudShadePixel` in
//! `renderer/textures/noise-textures.js`.

use super::byte::byte_of;
use crate::sea_ice::floe_pattern;

/// Width and height of the map, in texels. Same value as `CLOUD_SHADE_TEXELS` in
/// noise-textures.js.
pub const CLOUD_SHADE_TEXELS: u32 = 128;

/// One texel of the map: the gray, 0–255, at `u` across and `v` down the texture as it is
/// painted, each 0–1. The sea ice breaks into floes by this map and the seabed's net of
/// light is made from it, so it is [`floe_pattern`] rounded to a byte: the picture of the
/// ice and the ice the avatar stands on come from one function.
#[must_use]
pub fn cloud_shade_pixel(u: f64, v: f64) -> u8 {
  byte_of(floe_pattern(u, v))
}
