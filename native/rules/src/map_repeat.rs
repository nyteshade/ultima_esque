//! Sizes that fit a wrapping map a whole number of times. Mirrors
//! `renderer/map-repeat.js`.
//!
//! The world wraps: a whole map further on is the same place. Anything laid over it as a
//! repeating pattern (the floes of the sea ice, the swell, the wave pattern, the lapping
//! of the shore) must therefore repeat a whole number of times across the map, or the
//! pattern at a place would depend on how many times the map had been gone round to
//! reach it.

use std::f64::consts::TAU;

use world::js_number::{max, round};

/// The size nearest `span` that fits the map a whole number of times, in meters: the map
/// over a whole number, at least one, so a pattern wanted larger than the map repeats
/// once across it. `span` is the size wanted for one repeat and `map_meters` how far the
/// map runs before it wraps, both in meters and above zero.
#[must_use]
pub fn repeat_fitting(span: f64, map_meters: f64) -> f64 {
  map_meters / max(1.0, round(map_meters / span))
}

/// The wave number nearest `per_meter` whose wave fits the map a whole number of times,
/// in radians per meter: a whole number of turns, at least one, over the map.
/// `per_meter` is the wave number wanted and `map_meters` how far the map runs before it
/// wraps, in meters; both above zero.
#[must_use]
pub fn wave_number_fitting(per_meter: f64, map_meters: f64) -> f64 {
  max(1.0, round(per_meter * map_meters / TAU)) * TAU / map_meters
}
