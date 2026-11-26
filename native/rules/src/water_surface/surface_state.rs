//! What the weather does to the water's surface. Mirrors `surfaceState` in
//! `renderer/water-surface.js`.

use world::js_number::max;

/// Wind, 0–1, above which wave tops break white. Same value as `CHOP_FROM` in
/// water-surface.js.
pub const CHOP_FROM: f64 = 0.4;

/// The range of wind over which the breaking fills in. Same value as `CHOP_RANGE` in
/// water-surface.js.
pub const CHOP_RANGE: f64 = 0.6;

/// How strongly the small waves tilt the surface in still air. Same value as
/// `WAVE_STRENGTH` in water-surface.js.
pub const WAVE_STRENGTH: f64 = 0.2;

/// How much full rain adds to [`WAVE_STRENGTH`]. Same value as `WAVE_STRENGTH_IN_RAIN`
/// in water-surface.js.
pub const WAVE_STRENGTH_IN_RAIN: f64 = 0.45;

/// How rough the surface is to light in still air, 0–1. Same value as `SHEEN` in
/// water-surface.js.
pub const SHEEN: f64 = 0.16;

/// How much full rain adds to [`SHEEN`]. Same value as `SHEEN_IN_RAIN` in
/// water-surface.js.
pub const SHEEN_IN_RAIN: f64 = 0.3;

/// The surface under one moment's weather. Rain breaks the surface up: the wave pattern
/// stands out and the sheen dulls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceState {
  /// How much of the sea is breaking white, 0–1.
  pub chop: f64,
  /// How strongly the small waves tilt the surface.
  pub wave_strength: f64,
  /// How rough the surface is to light, 0–1.
  pub sheen: f64,
}

impl SurfaceState {
  /// The surface when it is raining `rain` hard and blowing `wind` hard, each 0–1.
  #[must_use]
  pub fn under(rain: f64, wind: f64) -> Self {
    Self {
      chop: max(0.0, wind - CHOP_FROM) / CHOP_RANGE,
      wave_strength: WAVE_STRENGTH + WAVE_STRENGTH_IN_RAIN * rain,
      sheen: SHEEN + SHEEN_IN_RAIN * rain,
    }
  }
}
