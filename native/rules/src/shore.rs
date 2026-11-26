//! The figures of where the sea meets the land: the foam that rides up and down the
//! beach, the sand it leaves dark, and the net of light on the seabed. Mirrors
//! `renderer/terrain/shore.js`, by which `renderer/terrain/ground-material.js` draws.
//!
//! The ground's shader takes these from here (rule 17 of the guidelines). What it does
//! with them runs on the GPU in both versions, so a fixture holds only the figures and
//! the two fitting functions to the JavaScript.

use world::js_number::{max, min};
use world::noise::smoothstep;

use crate::map_repeat::{repeat_fitting, wave_number_fitting};
use crate::textures::GROUND_DETAIL_BASE;
use crate::tide_height::TIDE_REACH;
use crate::water_surface::swell_most;

/// How rough the dry ground is to light, 0–1: nearly matt. Same value as
/// `GROUND_ROUGHNESS` in ground-material.js, a three.js `MeshStandardMaterial`: such a
/// surface still mirrors a little, which is taken off its matt light, and shows a broad
/// dim highlight. The ground's shader lights it by the same model as the water.
pub const GROUND_ROUGHNESS: f64 = 0.95;

/// How fast the lapping's phase runs, in radians per second. Same value as `LAP.rate` in
/// shore.js.
pub const LAP_RATE: f64 = 0.9;

/// The wave numbers wanted for the lapping along the shore, east and south, in radians
/// per meter; [`lap_wave`] fits them to a map. Same values as `LAP.east` and `LAP.south`.
pub const LAP_ALONG: [f64; 2] = [0.06, 0.045];

/// How far the thin edge of the water rides up and down the beach from the middle of its
/// run, in meters of height. Same value as `LAP.reach`.
pub const LAP_REACH: f64 = 0.1;

/// How far above the sea's surface, as it is drawn at that place and moment
/// (`water_surface::sea_surface_at`), the thin edge of the water has run in the middle of
/// its ride, in meters: more than [`LAP_REACH`], so the edge is always above the surface
/// and the foam starts where the water is seen to meet the sand. Same value as `LAP.mean`.
pub const LAP_MEAN: f64 = 0.14;

/// Foam lies from the water's edge up to where the lap has run, thinning as it goes.
/// Under the water it is whole to the first of these depths below the surface and gone by
/// the second, in meters: the bed shows it only in the last centimeters of water. Same
/// values as `FOAM_EDGE` in shore.js.
pub const FOAM_EDGE: [f64; 2] = [0.01, 0.055];

/// How thick the foam must lie before any of it shows, and where it shows whole. Thickness
/// runs from 1 at the water's edge to 0 where the lap has run to, moved by the ground's
/// grain. The second being 1, the foam is whole only at the water's edge (and a little way
/// up where the grain is light) and fades all the way up the beach; the first being above
/// 0, the last quarter of the run-up is bare wet sand, as it is once the foam has sunk in.
/// Same values as `FOAM_SHOWS`.
pub const FOAM_SHOWS: [f64; 2] = [0.25, 1.0];

/// Colour of the foam, in linear red, green and blue. Same values as `FOAM_COLOR`.
pub const FOAM_COLOR: [f64; 3] = [0.94, 0.96, 0.97];

/// How much of the foam's colour shows at most, 0–1. Same value as `FOAM_STRENGTH`.
pub const FOAM_STRENGTH: f64 = 0.7;

/// The foam line is broken up by the ground's grain, read at this many times its usual
/// scale. Same value as `FOAM_BREAKS.repeat`.
pub const FOAM_BREAKS_REPEAT: f64 = 0.37;

/// Size of one repeat of the ground's grain as the ground is drawn with it, in meters.
/// Same value as `DETAIL_TILE` in `renderer/terrain/chunk-geometry.js`.
pub const DETAIL_TILE: f64 = 6.4;

/// A grain lighter or darker than this thickens or thins the foam: the gray the grain has
/// with no grain. Same value as `FOAM_BREAKS.mean`, which is `GROUND_DETAIL_BASE`.
pub const FOAM_BREAKS_MEAN: f64 = GROUND_DETAIL_BASE;

/// The foam is thickened or thinned by this many times the grain's difference from
/// [`FOAM_BREAKS_MEAN`]. The grain strays about 0.08 either side of its mean, so with a
/// gain of 4 it moves the foam's edge a third of the run-up either way: enough to tear the
/// upper half of the foam into patches and leave it whole at the water's edge. Same value
/// as `FOAM_BREAKS.gain`.
pub const FOAM_BREAKS_GAIN: f64 = 4.0;

/// Sand the sea has just left stays dark up to this far above high water, in meters, and
/// the darkness has faded to nothing by the second. Same values as `DAMP.from` and
/// `DAMP.to`.
pub const DAMP_RANGE: [f64; 2] = [0.2, 0.75];

/// How much darker damp sand is, 0–1. Same value as `DAMP.strength`.
pub const DAMP_STRENGTH: f64 = 0.3;

/// Sizes wanted for the two patterns the net of light on the seabed is made from, in
/// meters; [`caustic_spans`] fits them to a map. Same values as `CAUSTIC_SPANS`.
pub const CAUSTIC_SPANS: [f64; 2] = [13.0, 17.0];

/// How fast the two patterns drift, in repeats per second. Same value as `CAUSTIC_DRIFT`.
pub const CAUSTIC_DRIFT: f64 = 0.03;

/// Which way each pattern drifts, as shares of [`CAUSTIC_DRIFT`] east and south. Same
/// values as `CAUSTIC_WAYS`.
pub const CAUSTIC_WAYS: [[f64; 2]; 2] = [[1.0, 0.6], [-0.8, -1.0]];

/// A bright line is drawn where the two patterns differ by less than this, 0–1. Same
/// value as `CAUSTIC_LINE`.
pub const CAUSTIC_LINE: f64 = 0.035;

/// The net of light comes in between these two depths, in meters. Same values as
/// `CAUSTIC_SHALLOWS`.
pub const CAUSTIC_SHALLOWS: [f64; 2] = [0.3, 1.8];

/// The net of light is gone again between these two depths, in meters. Same values as
/// `CAUSTIC_DEPTHS`.
pub const CAUSTIC_DEPTHS: [f64; 2] = [8.0, 20.0];

/// How much the net of light brightens the bed at most. Same value as `CAUSTIC_STRENGTH`.
pub const CAUSTIC_STRENGTH: f64 = 0.7;

/// How much foam lies on a point of the beach, 0–1, before the ground's own say (none
/// gathers on soil) and [`FOAM_STRENGTH`]. Mirrors `foamAt`; the ground's shader works out
/// the same on the GPU.
///
/// `dry` is how far the ground stands above the sea's surface as it is drawn at that place
/// and moment, in meters (below 0 it is under the water); `lap` is how far above the
/// surface the water's thin edge has run there, in meters ([`LAP_MEAN`] and up to
/// [`LAP_REACH`] more or less, so above 0); `grain` is the ground's grain there, 0–1. The
/// answer is 1 where the foam is whole, at the water's edge; it thins up the beach to
/// nothing where the lap has run to, torn into patches by the grain on the way, and is gone
/// under the water within `FOAM_EDGE[1]` of the surface.
#[must_use]
pub fn foam_at(dry: f64, lap: f64, grain: f64) -> f64 {
  let thick = 1.0 - min(1.0, max(0.0, dry / lap)) + (grain - FOAM_BREAKS_MEAN) * FOAM_BREAKS_GAIN;

  smoothstep(FOAM_SHOWS[0], FOAM_SHOWS[1], thick)
    * (1.0 - smoothstep(FOAM_EDGE[0], FOAM_EDGE[1], -dry))
}

/// The foam can only lie on ground between these two heights above mean sea level, in
/// meters: the tide and the swell together carry the surface at most `TIDE_REACH +
/// swell_most()` either way, the foam reaches `FOAM_EDGE[1]` below the surface and the lap
/// runs at most `LAP_MEAN + LAP_REACH` above it. Ground outside them is drawn without
/// working out where the surface is. Mirrors `FOAM_HEIGHTS`.
#[must_use]
pub fn foam_heights() -> [f64; 2] {
  [
    -(TIDE_REACH + swell_most() + FOAM_EDGE[1]),
    TIDE_REACH + swell_most() + LAP_MEAN + LAP_REACH,
  ]
}

/// The wave numbers the lapping runs along the shore by, east and south, in radians per
/// meter, on a map `width_of_map` meters from west to east and `depth_of_map` meters from
/// north to south: [`LAP_ALONG`], each fitted so that the lapping repeats a whole number
/// of times before the map wraps. Mirrors `lapWave`.
#[must_use]
pub fn lap_wave(width_of_map: f64, depth_of_map: f64) -> [f64; 2] {
  [
    wave_number_fitting(LAP_ALONG[0], width_of_map),
    wave_number_fitting(LAP_ALONG[1], depth_of_map),
  ]
}

/// The sizes of the two patterns of the seabed's net of light along a side of the map
/// that runs `map_meters` before it wraps, in meters: [`CAUSTIC_SPANS`] fitted to the
/// map. Mirrors `causticSpans`.
#[must_use]
pub fn caustic_spans(map_meters: f64) -> [f64; 2] {
  CAUSTIC_SPANS.map(|span| repeat_fitting(span, map_meters))
}

/// The size of one repeat of the grain the foam line is broken up by, along a side of the
/// map that runs `map_meters` before it wraps, in meters: the grain's own repeat
/// ([`DETAIL_TILE`]) over [`FOAM_BREAKS_REPEAT`], fitted to the map.
///
/// ground-material.js reads the grain through each chunk's texture coordinates times
/// `FOAM_BREAKS.repeat`, which repeats every `DETAIL_TILE / FOAM_BREAKS.repeat` meters:
/// 296 times across Meridian, a whole number, so the two agree there. Fitted, the foam's
/// breaks are the same a whole map further on whatever the map's size.
#[must_use]
pub fn foam_breaks_span(map_meters: f64) -> f64 {
  repeat_fitting(DETAIL_TILE / FOAM_BREAKS_REPEAT, map_meters)
}
