//! How far the haze lets the eye see out of doors. Mirrors the fog that the frame
//! function of `renderer/main.js` sets each frame.
//!
//! The JavaScript is written inside that function, which needs a page to run, so no
//! fixture holds this port to it: the figures were carried over by hand and each names
//! the line it came from.

use world::js_number::{max, min};

/// The hour mist is thickest, and how many hours either side of it mist lasts. Same
/// values as `Math.abs(air.light.hour - 6.4) / 1.5` in main.js.
const MIST_HOUR: f64 = 6.4;
/// See [`MIST_HOUR`].
const MIST_HOURS: f64 = 1.5;

/// Where what falls is snow, mist is this much of what it would be. Same value as
/// `freezing ? 0.4 : 1`.
const MIST_WHEN_FREEZING: f64 = 0.4;

/// Mist and blown sand at their thickest each take this share off how far the eye sees.
/// Same value as both `0.6`s of `sight`.
const SIGHT_LOST: f64 = 0.6;

/// The haze begins this far beyond the camera's own distance from the avatar, in meters.
/// Same value as `rig.distance() + 120`.
const NEAR_BEYOND_METERS: f64 = 120.0;

/// Mist at its thickest brings the start of the haze this much nearer still. Same value
/// as `1 - 0.7 * mist`.
const NEAR_LOST_TO_MIST: f64 = 0.7;

/// The haze is complete no further off than this share of the map's width, so the eye
/// never reaches the far side of a map that repeats. Same value as
/// `manifest.widthTiles * ts * 0.4`.
const FAR_SHARE_OF_MAP: f64 = 0.4;

/// The haze is complete at this many times the camera's distance, plus the second, in
/// meters. Same values as `rig.distance() * 1.6 + 700`.
const FAR_PER_DISTANCE: f64 = 1.6;
/// See [`FAR_PER_DISTANCE`].
const FAR_BEYOND_METERS: f64 = 700.0;

/// How dry each kind of country is, 0–1, by terrain ID. Country not listed gets its full
/// share of rain and of mist. Same values as `ARID` in main.js.
const ARID: [(&str, f64); 3] = [("desert", 1.0), ("savanna", 0.5), ("lava", 0.6)];

/// How dry the country of terrain `terrain` is, 0–1. Mirrors `ARID[terrain] ?? 0`.
#[must_use]
pub fn arid_of(terrain: &str) -> f64 {
  ARID
    .iter()
    .find(|(known, _)| *known == terrain)
    .map_or(0.0, |(_, dryness)| *dryness)
}

/// How thick the morning mist is, 0–1, at `hour` of the day, in country that is `arid`
/// (0–1), where what falls is snow or is not. Mist gathers on mild mornings and burns off
/// as the sun climbs; dry country has none to gather.
#[must_use]
pub fn mist(hour: f64, arid: f64, freezing: bool) -> f64 {
  max(0.0, 1.0 - (hour - MIST_HOUR).abs() / MIST_HOURS)
    * (1.0 - arid)
    * (if freezing { MIST_WHEN_FREEZING } else { 1.0 })
}

/// The haze between the eye and the distance: nothing is hazed nearer than `near_meters`,
/// and everything is lost in it by `far_meters`, both measured straight ahead of the
/// camera. Between the two the ground fades smoothly into the haze's colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fog {
  /// Where the haze begins, in meters ahead of the camera.
  pub near_meters: f64,
  /// Where the haze is complete, in meters ahead of the camera.
  pub far_meters: f64,
}

impl Fog {
  /// The haze out of doors for a camera `camera_distance` meters from what it looks at,
  /// when the weather lets the eye see `visibility` of a clear day's distance, with `mist`
  /// and blown `dust` in the air (0–1 each), on a map `map_width_meters` wide.
  #[must_use]
  pub fn outdoors(
    camera_distance: f64,
    visibility: f64,
    mist: f64,
    dust: f64,
    map_width_meters: f64,
  ) -> Self {
    let sight = visibility * (1.0 - SIGHT_LOST * mist) * (1.0 - SIGHT_LOST * dust);

    Self {
      near_meters: (camera_distance + NEAR_BEYOND_METERS)
        * sight
        * (1.0 - NEAR_LOST_TO_MIST * mist),
      far_meters: sight
        * min(
          map_width_meters * FAR_SHARE_OF_MAP,
          camera_distance * FAR_PER_DISTANCE + FAR_BEYOND_METERS,
        ),
    }
  }
}
