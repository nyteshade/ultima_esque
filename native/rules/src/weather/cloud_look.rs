//! How the cloud layer looks under a weather: how high and wide it is, how thick cloud
//! must be to show, how it is tinted and where it thins out. Mirrors
//! `renderer/weather/cloud-look.js`.

use world::js_number::pow;
use world::noise::smoothstep;

use crate::color::{Rgb, lerp, scale, srgb_to_linear};

/// Height of the cloud layer above sea level, in meters. Same value as `CLOUD_HEIGHT` in
/// cloud-look.js.
pub const CLOUD_HEIGHT: f64 = 520.0;

/// How high the cloud layer hangs in the scene being drawn, in meters. `sea_height` is the
/// height of mean sea level in that scene, in meters: the world's (`sea_level` of its
/// manifest, in tiles, by the tile's size) out in the world, and the floor's, which is 0,
/// in a walled yard, whose scene has no sea. Mirrors `cloudLayerHeight`.
#[must_use]
pub fn cloud_layer_height(sea_height: f64) -> f64 {
  sea_height + CLOUD_HEIGHT
}

/// Radius of the disc of sky the cloud layer is drawn on, in meters. Same value as
/// `CLOUD_RADIUS`.
pub const CLOUD_RADIUS: f64 = 3800.0;

/// How far out from the middle of the disc, as a share of its radius, a corner must be to
/// be drawn clear. The disc is a fan from its middle to its rim, so its middle is solid
/// and its rim clear, and the cloud thins evenly between: it has no visible edge. Same
/// value as `CLOUD_CLEAR_FROM`.
pub const CLOUD_CLEAR_FROM: f64 = 0.5;

/// Colour of fair-weather cloud. Same value as `CLOUD_WHITE`.
pub const CLOUD_WHITE: [u8; 3] = [0xff, 0xff, 0xff];

/// Colour of rain cloud. Same value as `CLOUD_STORM`.
pub const CLOUD_STORM: [u8; 3] = [0x6f, 0x75, 0x7c];

/// How far a full cover lowers the thickness at which cloud shows, from 1 under a sky
/// with none. Same value as `CLOUD_EDGE_FALL`.
pub const CLOUD_EDGE_FALL: f64 = 0.75;

/// The power the cover is raised to first, so the first clouds come quickly. Same value
/// as `CLOUD_EDGE_CURVE`.
pub const CLOUD_EDGE_CURVE: f64 = 0.8;

/// Cloud goes from clear to solid over this much thickness above the edge. Same value as
/// `CLOUD_SOFT_EDGE`.
pub const CLOUD_SOFT_EDGE: f64 = 0.05;

/// Seen from below, the thick middle of a cloud is gray and its thin rim bright: the
/// underside starts to darken this far above the edge. Same value as
/// `CLOUD_UNDERSIDE_FROM`.
pub const CLOUD_UNDERSIDE_FROM: f64 = 0.04;

/// The underside is darkest this far above the edge. Same value as `CLOUD_UNDERSIDE_FULL`.
pub const CLOUD_UNDERSIDE_FULL: f64 = 0.3;

/// The share of its light the underside loses at its darkest. Same value as
/// `CLOUD_UNDERSIDE_DARK`.
pub const CLOUD_UNDERSIDE_DARK: f64 = 0.42;

/// How thick cloud must be to show, 0–1, when the clouds hide `cover` of the sky, 0–1.
/// Lower it and the clouds grow and join. The answer goes through `Math.pow`.
#[must_use]
pub fn cloud_edge_for(cover: f64) -> f64 {
  1.0 - CLOUD_EDGE_FALL * pow(cover, CLOUD_EDGE_CURVE)
}

/// The colour the cloud map is multiplied by, in linear light: `gray` is how far toward
/// rain cloud, 0–1, and `light` how much daylight falls on the clouds, 0–1.
#[must_use]
pub fn cloud_tint(gray: f64, light: f64) -> Rgb {
  scale(
    lerp(
      srgb_to_linear(CLOUD_WHITE),
      srgb_to_linear(CLOUD_STORM),
      gray,
    ),
    light,
  )
}

/// How solid a corner of the cloud disc is, 1 for solid and 0 for clear, when it is `rim`
/// of the radius from the middle.
#[must_use]
pub fn cloud_rim_alpha(rim: f64) -> f64 {
  if rim > CLOUD_CLEAR_FROM { 0.0 } else { 1.0 }
}

/// How much of the sky behind it the cloud hides at a point, 0 for clear sky to 1 for
/// solid cloud: `edge` is how thick cloud must be to show ([`cloud_edge_for`]), `thick`
/// how thick the cloud map is there, 0–1, and `rim` how solid the disc is there, 0–1.
/// Runs on the GPU in both versions; this is the same figures in plain arithmetic.
#[must_use]
pub fn cloud_opacity(edge: f64, thick: f64, rim: f64) -> f64 {
  smoothstep(edge, edge + CLOUD_SOFT_EDGE, thick) * rim
}

/// How much of its light the underside of the cloud keeps at a point: 1 at a cloud's thin
/// rim down to `1 - CLOUD_UNDERSIDE_DARK` in its middle. `edge` and `thick` are as for
/// [`cloud_opacity`]. Runs on the GPU in both versions; this is the same figures in plain
/// arithmetic.
#[must_use]
pub fn cloud_underside(edge: f64, thick: f64) -> f64 {
  1.0
    - smoothstep(
      edge + CLOUD_UNDERSIDE_FROM,
      edge + CLOUD_UNDERSIDE_FULL,
      thick,
    ) * CLOUD_UNDERSIDE_DARK
}
