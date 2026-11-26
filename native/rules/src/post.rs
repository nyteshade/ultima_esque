//! The figures of the last steps of drawing a frame: soft shadow where surfaces crowd
//! together, glow from what is very bright, darker corners, and the curve that brings the
//! light down to what a screen can show. Mirrors `renderer/post.js`, and the two lines of
//! `renderer/main.js` that choose the tone mapping.
//!
//! In the browser these steps run on the GPU, so no fixture holds a number here to the
//! JavaScript: each was carried over by hand and names where it came from.

use crate::fog::Fog;

/// How bright the picture is made before the tone curve. Same value as
/// `renderer.toneMappingExposure` in main.js. The curve is ACES filmic
/// (`THREE.ACESFilmicToneMapping`).
pub const EXPOSURE: f64 = 0.93;

/// Soft shadow is worked out at this share of the picture's width and height. Same value
/// as `occlusion.resolutionScale` in post.js.
pub const OCCLUSION_RESOLUTION: f64 = 0.5;

/// How far round a point other surfaces darken it, in meters. Same value as
/// `occlusion.radius` in post.js.
pub const OCCLUSION_RADIUS_METERS: f64 = 1.4;

/// A surface this much nearer or further than the point, in meters, is taken to be some
/// other thing in front or behind and does not darken it. Same value as
/// `occlusion.thickness` in post.js.
pub const OCCLUSION_THICKNESS_METERS: f64 = 2.5;

/// How many places round a point are looked at. Same value as `occlusion.samples` in
/// post.js.
pub const OCCLUSION_SAMPLES: u32 = 12;

/// A point wholly hemmed in keeps this much of its light, and the rest goes with how
/// hemmed in it is. Same values as `soft.mul(0.85).add(0.15)` in post.js.
pub const OCCLUSION_FLOOR: f64 = 0.15;
/// See [`OCCLUSION_FLOOR`].
pub const OCCLUSION_SPAN: f64 = 0.85;

/// Strength of the glow, how widely it spreads (0–1), and how bright a thing must be to
/// glow at all. Same values as `bloom(shaded, 0.42, 0.5, 0.9)` in post.js.
pub const BLOOM_STRENGTH: f64 = 0.42;
/// See [`BLOOM_STRENGTH`].
pub const BLOOM_RADIUS: f64 = 0.5;
/// See [`BLOOM_STRENGTH`].
pub const BLOOM_THRESHOLD: f64 = 0.9;

/// The corners darken from this distance from the middle of the picture to the second,
/// both in shares of its width and height, where they have lost the third of their light.
/// Same values as `smoothstep(0.42, 0.95, corner).mul(0.34)` in post.js.
pub const VIGNETTE_FROM: f64 = 0.42;
/// See [`VIGNETTE_FROM`].
pub const VIGNETTE_FULL: f64 = 0.95;
/// See [`VIGNETTE_FROM`].
pub const VIGNETTE_STRENGTH: f64 = 0.34;

/// Soft shadow begins to fade at this share of the distance where the haze begins. Same
/// value as `fog.near * 0.5` in post.js.
const FADE_FROM_SHARE_OF_NEAR: f64 = 0.5;

/// Soft shadow is gone this share of the way from where the haze begins to where it is
/// complete. Same value as `(fog.far - fog.near) * 0.55` in post.js.
const FADE_FULL_SHARE_OF_HAZE: f64 = 0.55;

/// The distances ahead of the camera, in meters, between which soft shadow fades out:
/// what the haze has hidden casts no visible shadow. Without this, distant things that
/// have faded into the haze would still show as dark specks. Mirrors `hazeNear` and
/// `hazeFar` in post.js.
#[must_use]
pub fn occlusion_fade(fog: &Fog) -> (f64, f64) {
  (
    fog.near_meters * FADE_FROM_SHARE_OF_NEAR,
    fog.near_meters + (fog.far_meters - fog.near_meters) * FADE_FULL_SHARE_OF_HAZE,
  )
}
