//! What the world looks like from under the sea. Mirrors `renderer/underwater.js`, by
//! which `renderer/main.js` sets the haze and the light when the camera is below the
//! surface.

use crate::color::{Rgb, scale, srgb_to_linear};
use crate::fog::Fog;

/// Colour of the water all around when the camera is under the sea, as red, green and
/// blue bytes. Same value as `UNDERWATER_COLOR` in underwater.js (`#0f5a78`).
pub const UNDERWATER_COLOR: [u8; 3] = [0x0f, 0x5a, 0x78];

/// What water does to the colour of the light that passes down through it: the share of
/// its red, green and blue that is left. Same values as `SEA_TINT` in underwater.js.
pub const SEA_TINT: Rgb = [0.42, 0.8, 1.0];

/// Under the sea the water begins to hide things this close to the camera, in meters.
/// Same value as `UNDERWATER_HAZE_FROM` in underwater.js.
pub const UNDERWATER_HAZE_FROM: f64 = 0.5;

/// Under the sea nothing is seen further than this beyond the camera's own distance from
/// what it looks at, in meters. Same value as `UNDERWATER_SIGHT` in underwater.js.
pub const UNDERWATER_SIGHT: f64 = 34.0;

/// How far the eye sees under the sea, for a camera `camera_distance` meters from what it
/// looks at. Mirrors `underwaterHaze`.
#[must_use]
pub fn underwater_haze(camera_distance: f64) -> Fog {
  Fog {
    near_meters: UNDERWATER_HAZE_FROM,
    far_meters: UNDERWATER_SIGHT + camera_distance,
  }
}

/// The colour everything fades to under the sea, in linear light, when the daylight is
/// `dim` of its full strength (the `dim` of the air, a little at night to 1 by day).
/// Mirrors `deepWater.set(UNDERWATER_COLOR).multiplyScalar(air.dim)` in main.js.
#[must_use]
pub fn underwater_color(dim: f64) -> Rgb {
  scale(srgb_to_linear(UNDERWATER_COLOR), dim)
}

/// The colour of the sun's or the moon's light once it has passed down through the sea.
/// Mirrors `seaLight.copy(air.light.lightColor).multiply(SEA_LIGHT)` in main.js.
#[must_use]
pub fn sea_light([red, green, blue]: Rgb) -> Rgb {
  [red * SEA_TINT[0], green * SEA_TINT[1], blue * SEA_TINT[2]]
}
