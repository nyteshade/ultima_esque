//! The fixed figures of the ground's grain in the ground's shader.

use super::detail_map::{DETAIL_MAP_TEXELS, SLOPE_GAIN, SLOPE_ZERO};
use super::grain_spans::GrainSpans;
use crate::narrow::narrow;
use crate::shader_source::WgslConstant;

/// The brightest a byte holds, which a texture gives back as 1.
const FULL: f64 = 255.0;

/// How strongly the grass's grain tilts the ground to the light, as three.js counts it:
/// the grain's gray at the next pixel less the gray here is multiplied by this to give
/// the slope. Same value as `bumpScale: 1.5` in ground-material.js.
const BUMP_SCALE: f64 = 1.5;

/// The figures terrain.wgsl needs to lay the grain on a map that runs `map_meters` east
/// and south before it wraps, as WGSL `const` lines.
pub(crate) fn grain_constants(map_meters: (f64, f64)) -> Vec<WgslConstant> {
  let spans = GrainSpans::on(map_meters);

  vec![
    WgslConstant::Vec2("DETAIL_SPAN", spans.detail.map(narrow)),
    WgslConstant::Vec3("ROCK_SPAN", spans.rock.map(narrow)),
    WgslConstant::F32("BUMP_SCALE", narrow(BUMP_SCALE)),
    // A texel of the detail map, in meters east and south, for turning a step over the
    // ground into a step over the map.
    WgslConstant::Vec2(
      "DETAIL_TEXEL",
      spans
        .detail
        .map(|span| narrow(span / f64::from(DETAIL_MAP_TEXELS))),
    ),
    // What the map gives back for no slope, as a texture gives a byte back, 0-1, and how
    // many times its own size the map holds a slope at.
    WgslConstant::F32("SLOPE_ZERO", narrow(f64::from(SLOPE_ZERO) / FULL)),
    WgslConstant::F32("SLOPE_GAIN", narrow(SLOPE_GAIN)),
  ]
}
