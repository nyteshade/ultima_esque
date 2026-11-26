//! The ground the sun's shadows cover, as `update` in `renderer/lighting.js` sizes it.

use world::js_number::{max, min};

/// The shadowed square reaches this many times the camera's distance either side of the
/// avatar. Same value as the `1.15` in `update`.
const REACH_PER_DISTANCE: f64 = 1.15;

/// The least and the most the shadowed square reaches either side of the avatar, in
/// meters. Same values as `Math.min(560, Math.max(50, …))` in `update`.
const LEAST_HALF_METERS: f64 = 50.0;
/// See [`LEAST_HALF_METERS`].
const MOST_HALF_METERS: f64 = 560.0;

/// The sun stands this much further off than the square is wide, in meters, so that what
/// stands between it and the square casts its shadow in. Same value as the `250` in
/// `update`.
const SUN_STANDOFF_METERS: f64 = 250.0;

/// Nearest distance from the sun that casts a shadow, in meters. Same value as
/// `shadowCamera.near` in `update`.
const NEAR_METERS: f64 = 1.0;

/// The ground the browser version's one shadow map covers: a square round the avatar that
/// grows as the camera zooms out, so a near view gets sharp shadows and a far view is
/// still shaded all over.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowCover {
  /// How far the square reaches either side of the avatar, in meters.
  pub half_meters: f64,
  /// Nearest distance from the sun that casts a shadow, in meters.
  pub near_meters: f64,
  /// Furthest distance from the sun that is shadowed, in meters.
  pub far_meters: f64,
  /// How far a surface is moved along its own normal before it is looked up in the shadow
  /// map, in meters, so that it does not shadow itself:
  /// [`ShadowCover::NORMAL_BIAS_TEXELS`] texels of the map.
  pub normal_bias_meters: f64,
}

impl ShadowCover {
  /// Width and height of the browser version's shadow map, in texels. Same value as
  /// `SHADOW_MAP_SIZE` in lighting.js.
  pub const MAP_SIZE: f64 = 4096.0;

  /// A surface is moved this many shadow-map texels along its normal before it is looked
  /// up. Same value as the `* 3` of `normalBias` in `update`.
  pub const NORMAL_BIAS_TEXELS: f64 = 3.0;

  /// The square for a camera `camera_distance` meters from the avatar. Mirrors `update`.
  #[must_use]
  pub fn around(camera_distance: f64) -> Self {
    let half = min(
      MOST_HALF_METERS,
      max(LEAST_HALF_METERS, camera_distance * REACH_PER_DISTANCE),
    );
    let reach = half * 2.0 + SUN_STANDOFF_METERS;

    Self {
      half_meters: half,
      near_meters: NEAR_METERS,
      far_meters: reach * 2.0,
      normal_bias_meters: 2.0 * half / Self::MAP_SIZE * Self::NORMAL_BIAS_TEXELS,
    }
  }
}
