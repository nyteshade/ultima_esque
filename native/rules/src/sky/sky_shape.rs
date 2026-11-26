//! The sizes, distances and fades of the sky's parts. Same values as the geometry and the
//! painted textures of `createSky` in `renderer/sky.js`.
//!
//! Sizes and distances are shares of the dome's radius: the sky follows the camera, so only
//! the angles they make at the eye matter.

/// Radius of the sky's dome, in meters. Same value as `radius` in `createSky`.
pub const RADIUS_METERS: f64 = 3400.0;

/// How far from the eye the sun, its glow and the moon are. Same value as the `0.96` in
/// `multiplyScalar(radius * 0.96)`.
pub const BODY_DISTANCE: f64 = 0.96;

/// Radius of the sun's disc. Same value as `radius * 0.022`.
pub const DISC_RADIUS: f64 = 0.022;

/// Radius of the glow round the sun. Same value as `radius * 0.3`.
pub const GLOW_RADIUS: f64 = 0.3;

/// Width and height of the square the moon's face is painted on. Same value as
/// `radius * 0.044`.
pub const MOON_SIDE: f64 = 0.044;

/// Radius of the ring of haze at the horizon, its height, and how far above the eye its
/// middle is. Same values as the `CylinderGeometry` and `band.position.y` in `createSky`.
pub const BAND_RADIUS: f64 = 0.96;
/// See [`BAND_RADIUS`].
pub const BAND_HEIGHT: f64 = 0.5;
/// See [`BAND_RADIUS`].
pub const BAND_CENTER: f64 = 0.15;

/// Colour of the sun's disc. Same value as the `#fffbe8` in `createSky`.
pub const DISC_COLOR: [u8; 3] = [0xff, 0xfb, 0xe8];

/// How thick the haze is down the ring, as pairs of how far down from the ring's top
/// (0–1) and thickness there (0–1), fading straight from each to the next: nothing at the
/// top, solid at and below eye level. Same values as the stops of `createHazeTexture`.
pub const HAZE_STOPS: [[f64; 2]; 5] = [
  [0.0, 0.0],
  [0.35, 0.22],
  [0.62, 0.8],
  [0.7, 1.0],
  [1.0, 1.0],
];

/// How strong the glow is across its disc, as pairs of distance from its middle (0–1 of
/// its radius) and strength there (0–1). Same values as the stops of `createGlowTexture`.
pub const GLOW_STOPS: [[f64; 2]; 3] = [[0.0, 1.0], [0.25, 0.45], [1.0, 0.0]];

/// Colour of the night sky overhead, and at the horizon and below. Same values as the
/// first two stops of `createStarTexture`. Between the zenith and the horizon the sky
/// fades straight from one to the other, in the colours' sRGB bytes as a canvas does.
pub const NIGHT_ZENITH: [u8; 3] = [0x03, 0x06, 0x0f];
/// See [`NIGHT_ZENITH`].
pub const NIGHT_HORIZON: [u8; 3] = [0x0a, 0x12, 0x24];

/// How far down the star picture the horizon is, 0 at the zenith and 1 straight down:
/// where the fade from [`NIGHT_ZENITH`] to [`NIGHT_HORIZON`] ends. Same value as the
/// middle stop of `createStarTexture`.
pub const NIGHT_HORIZON_AT: f64 = 0.5;

/// Width and height of the picture the stars are painted on, in pixels. It wraps once
/// round the sky, so a pixel at the horizon is a full turn over this width across. Same
/// values as `canvas.width` and `canvas.height` in `createStarTexture`.
pub const STAR_PICTURE_WIDTH: f64 = 4096.0;
/// See [`STAR_PICTURE_WIDTH`].
pub const STAR_PICTURE_HEIGHT: f64 = 2048.0;
