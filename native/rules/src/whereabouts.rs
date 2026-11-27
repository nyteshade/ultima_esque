//! What kind of place a point on the map is. Mirrors `renderer/whereabouts.js`.

use crate::rules_error::RulesError;
use crate::sea_ice::{ICE_FROM, sea_ice_at};
use crate::terrain_id_at::terrain_id_at;
use world::noise::smoothstep;
use world::{Manifest, WorldSampler};

/// Terrain cold enough that rain falls as snow. Same values as `FREEZING` in
/// whereabouts.js.
const FREEZING: [&str; 3] = ["snow", "tundra", "taiga"];

/// What is underfoot out on the sea ice, whatever lies beneath it. Same value as the
/// `'snow'` in `whereabouts`.
const ON_ICE_TERRAIN: &str = "snow";

/// Height of the snow line above the sea at the equator, in meters: only the highest
/// crags of the world's 300 m massifs carry snow there (`tools/relief/relief.mjs`). It
/// holds there to [`SNOW_LINE_FALLS_FROM`] and falls to the sea by
/// [`SNOW_LINE_AT_SEA_FROM`]. Same value as `SNOW_LINE_AT_EQUATOR` in whereabouts.js,
/// where the basis of all three is given; the ground's colouring reads the line through
/// [`snow_line_above_sea`].
pub(crate) const SNOW_LINE_AT_EQUATOR: f64 = 300.0;

/// The latitude, 0 at the equator and 1 at a pole, to which the snow line holds at its
/// height at the equator: where the world's boreal forest begins at sea level. Same value
/// as `SNOW_LINE_FALLS_FROM` in whereabouts.js.
pub(crate) const SNOW_LINE_FALLS_FROM: f64 = 0.66;

/// The latitude from which the snow line stands at the sea: where the world's polar
/// snowfields begin. Same value as `SNOW_LINE_AT_SEA_FROM` in whereabouts.js.
pub(crate) const SNOW_LINE_AT_SEA_FROM: f64 = 0.91;

/// Says how high the snow line stands above the sea, in meters. `latitude` is 0 at the
/// equator and 1 at a pole. Mirrors `snowLineAboveSea` in whereabouts.js.
pub fn snow_line_above_sea(latitude: f64) -> f64 {
  SNOW_LINE_AT_EQUATOR * (1.0 - smoothstep(SNOW_LINE_FALLS_FROM, SNOW_LINE_AT_SEA_FROM, latitude))
}

/// Says how high the snow line is, in meters, on the scale heights are measured on (not
/// above the sea). `latitude` is 0 at the equator and 1 at a pole; `sea_level_meters` is
/// the height of the sea, in meters: the world's sea level, which is in tiles, times the
/// size of a tile. A snow line is measured from the sea. Mirrors `snowLine` in
/// whereabouts.js.
pub fn snow_line(latitude: f64, sea_level_meters: f64) -> f64 {
  sea_level_meters + snow_line_above_sea(latitude)
}

/// Sea ice bears weight where it covers more than this share of the water. Same value
/// as the `0.5` in `whereabouts`.
const ICE_BEARS_FROM: f64 = 0.5;

/// The equator is this share of the way down the map. Same value as the `0.5` in
/// `whereabouts`.
const EQUATOR: f64 = 0.5;

/// Distance from the equator as a share of the map, times this, is latitude 0–1. Same
/// value as the `* 2` in `whereabouts`.
const LATITUDE_SPAN: f64 = 2.0;

/// What a place is like, for the weather, the sound and everything else that depends
/// on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Whereabouts<'manifest> {
  /// ID of what is underfoot. Out on the sea ice that is snow, whatever lies beneath it.
  pub terrain: &'manifest str,
  /// True out on the sea ice.
  pub on_ice: bool,
  /// 0 at the equator, 1 at a pole.
  pub latitude: f64,
  /// True where what falls is snow: in cold country, far enough toward a pole for the
  /// sea to freeze ([`ICE_FROM`]), or above the snow line, which comes down toward the
  /// poles.
  pub freezing: bool,
}

/// Works out what kind of place a point on the map is. `x` and `y` are the point, in
/// tiles; `altitude` is how high the one asking is, in meters, on the scale heights are
/// measured on: the sea is at the manifest's sea level, in tiles, not at 0.
///
/// # Errors
///
/// A [`RulesError`] when there is no terrain to read at the point: a coordinate is not
/// finite, or the grid names a terrain the manifest does not list. The JavaScript
/// throws a `RangeError` there, with the same words.
pub fn whereabouts<'manifest>(
  manifest: &'manifest Manifest,
  sampler: &WorldSampler<'_>,
  x: f64,
  y: f64,
  altitude: f64,
) -> Result<Whereabouts<'manifest>, RulesError> {
  let tile = manifest.tile_size_meters;
  let width_tiles = f64::from(manifest.width_tiles);
  let height_tiles = f64::from(manifest.height_tiles);
  let under = terrain_id_at(manifest, sampler, x, y)?;
  let on_ice = sampler.height_at(x, y) < manifest.sea_level
    && sea_ice_at(x * tile, y * tile, width_tiles * tile, height_tiles * tile) > ICE_BEARS_FROM;
  let terrain = if on_ice { ON_ICE_TERRAIN } else { under };
  let latitude = ((((y / height_tiles) % 1.0) + 1.0) % 1.0 - EQUATOR).abs() * LATITUDE_SPAN;

  Ok(Whereabouts {
    terrain,
    on_ice,
    latitude,
    // Beyond the latitude where the sea begins to freeze it is always cold enough to snow.
    freezing: FREEZING.contains(&terrain)
      || latitude > ICE_FROM
      || altitude > snow_line(latitude, manifest.sea_level * tile),
  })
}
