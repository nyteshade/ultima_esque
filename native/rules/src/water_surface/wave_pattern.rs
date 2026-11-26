//! The small waves that catch the light. Mirrors `waveTile` and `waveOffset` in
//! `renderer/water-surface.js`.

use crate::map_repeat::repeat_fitting;

/// Size wanted for one repeat of the small-wave pattern, in meters. Same value as
/// `WAVE_TILE` in water-surface.js.
pub const WAVE_TILE: f64 = 28.0;

/// How fast the small-wave pattern drifts east and north, in repeats per second. Same
/// values as `WAVE_DRIFT` in water-surface.js.
pub const WAVE_DRIFT: [f64; 2] = [0.02, 0.012];

/// The size of one repeat of the small-wave pattern along a side of the map that runs
/// `map_meters` before it wraps, in meters: [`WAVE_TILE`] fitted to the map.
#[must_use]
pub fn wave_tile(map_meters: f64) -> f64 {
  repeat_fitting(WAVE_TILE, map_meters)
}

/// How far the small-wave pattern has drifted, as the browser version sets its texture's
/// offset: across and up the texture, in repeats, each within one repeat of zero. `x` and
/// `z` are where the middle of the drawn surface is, in meters east and south; the tiles
/// are the size of one repeat each way, in meters.
#[must_use]
pub fn wave_offset(x: f64, z: f64, seconds: f64, tile_across: f64, tile_along: f64) -> [f64; 2] {
  [
    (x / tile_across + seconds * WAVE_DRIFT[0]) % 1.0,
    (-z / tile_along + seconds * WAVE_DRIFT[1]) % 1.0,
  ]
}
