//! How much ice covers the sea at a point. Mirrors `renderer/sea-ice.js`.
//!
//! The water's shader repeats this rule, and takes these constants from here (rule 17
//! of the guidelines); `whereabouts` asks it whether the avatar stands on ice.

use world::js_number::{max, min};
use world::noise::{fbm, smoothstep};

use crate::map_repeat::repeat_fitting;

/// Latitude, 0 at the equator and 1 at a pole, where sea ice begins. Same value as
/// `ICE_FROM` in sea-ice.js.
pub const ICE_FROM: f64 = 0.86;

/// Latitude at which the sea ice is solid. Same value as `ICE_FULL` in sea-ice.js.
pub const ICE_FULL: f64 = 0.97;

/// Sizes wanted for the large and the small pattern the floes are broken into, in
/// meters. Same values as `FLOE_SPANS` in sea-ice.js. [`floe_spans`] gives the sizes
/// used: the nearest that repeat a whole number of times across the map.
pub const FLOE_SPANS: [f64; 2] = [140.0, 31.0];

/// How much the large and the small pattern each count toward where the ice breaks.
/// Same values as `FLOE_WEIGHTS` in sea-ice.js.
pub const FLOE_WEIGHTS: [f64; 2] = [0.65, 0.35];

/// How much of the pattern is ice at the edge of the ice and at the pole: less is more.
/// Same values as `FLOE_EDGES` in sea-ice.js.
pub const FLOE_EDGES: [f64; 2] = [0.78, 0.34];

/// Lattice cells across one repeat of the floe map in its first octave. Same value as
/// the `3` in `floePattern`.
const FLOE_CYCLES: f64 = 3.0;

/// Octaves of noise in the floe map. Same value as the `4` in `floePattern`.
const FLOE_OCTAVES: u32 = 4;

/// Seed of the floe map's noise. Same value as the `1601` in `floePattern`.
const FLOE_SEED: f64 = 1601.0;

/// The noise, which runs from -1 to 1, is lifted by this and divided by
/// [`FLOE_NOISE_RANGE`] to fill 0–1, stretched a little so its extremes are cut off.
/// Same value as the `0.62` in `floePattern`.
const FLOE_NOISE_LIFT: f64 = 0.62;

/// Twice [`FLOE_NOISE_LIFT`]. Same value as the `1.24` in `floePattern`.
const FLOE_NOISE_RANGE: f64 = 1.24;

/// How far above the breaking point the pattern must rise for the ice to be whole: the
/// width of a floe's soft edge, in map value. Same value as the `0.025` in `seaIceAt`.
pub const FLOE_EDGE_WIDTH: f64 = 0.025;

/// How icy the latitude must be before floes show at full strength, 0–1. Same value as
/// the `0.05` in `seaIceAt`.
pub const FLOE_FADE_IN: f64 = 0.05;

/// The equator is this share of the way down the map. Same value as the `0.5` in
/// `seaIceAt`.
pub const EQUATOR: f64 = 0.5;

/// Distance from the equator as a share of the map, times this, is latitude 0–1. Same
/// value as the `* 2` in `seaIceAt`.
pub const LATITUDE_SPAN: f64 = 2.0;

/// The part of a number after its whole part, counted up from the whole number below:
/// `fract` in sea-ice.js. Never negative for a finite number.
fn fract(x: f64) -> f64 {
  x - x.floor()
}

/// The value painted into the floe map at a point, 0–1. `u` and `v` are positions across
/// and along the pattern, in repeats.
///
/// The water's shader reads the same map as a texture, whose rows run the other way up
/// from the painting, so [`sea_ice_at`] turns `v` over before asking.
pub fn floe_pattern(u: f64, v: f64) -> f64 {
  let noise = fbm(fract(u), fract(v), FLOE_CYCLES, FLOE_OCTAVES, FLOE_SEED);

  min(1.0, max(0.0, (noise + FLOE_NOISE_LIFT) / FLOE_NOISE_RANGE))
}

/// The sizes of the large and the small floe pattern along one side of a map, in meters:
/// [`FLOE_SPANS`], each fitted to repeat a whole number of times before the map wraps
/// after `map_meters`, so that a floe is where it is however the point was reached.
#[must_use]
pub fn floe_spans(map_meters: f64) -> [f64; 2] {
  FLOE_SPANS.map(|span| repeat_fitting(span, map_meters))
}

/// Says how far the sea has frozen over `z` meters down a map that runs `depth_of_map`
/// meters from pole to pole and back: 0 where there is no ice at all, 1 from where the
/// pack is solid, and between the two where floes thin out toward open water. The swell
/// and the tide die away by as much. NaN for a depth of zero or a number that is not
/// finite, as in the JavaScript.
#[must_use]
pub fn ice_cover(z: f64, depth_of_map: f64) -> f64 {
  let latitude = (fract(z / depth_of_map) - EQUATOR).abs() * LATITUDE_SPAN;

  smoothstep(ICE_FROM, ICE_FULL, latitude)
}

/// Says how much ice covers the sea at a point: none over most of the map, scattered
/// floes toward the poles and solid pack at them. 0 is open water, 1 is ice, and between
/// the two is a floe's edge.
///
/// `x` and `z` are the point, in meters; `width_of_map` is how far the map runs from west
/// to east before it wraps and `depth_of_map` how far it runs from pole to pole and back,
/// in meters. Both the picture of the ice and whether the avatar can stand on it come
/// from here, and the answer is the same a whole map further on in either direction, as
/// the world is. A width or depth of zero, or anything that is not a finite number, gives
/// NaN, as in the JavaScript; `World::load` refuses a manifest whose map has no width or
/// height or whose tiles have no size, so no loaded world asks with one.
#[must_use]
pub fn sea_ice_at(x: f64, z: f64, width_of_map: f64, depth_of_map: f64) -> f64 {
  let icy = ice_cover(z, depth_of_map);

  if icy <= 0.0 {
    return 0.0;
  }

  let across = floe_spans(width_of_map);
  let along = floe_spans(depth_of_map);
  let mut map = 0.0;

  for ((weight, across), along) in FLOE_WEIGHTS.into_iter().zip(across).zip(along) {
    map += weight * floe_pattern(x / across, 1.0 - fract(z / along));
  }

  let edge = FLOE_EDGES[0] + (FLOE_EDGES[1] - FLOE_EDGES[0]) * icy;

  smoothstep(edge, edge + FLOE_EDGE_WIDTH, map) * smoothstep(0.0, FLOE_FADE_IN, icy)
}
