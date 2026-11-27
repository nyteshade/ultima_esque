//! The figures the shader of ground cover reads, written into it from here.

use rules::grass::{
  BLADE_HEIGHT, BLADE_WIDTH, FADE_FROM, GUST_IN_STILL_AIR, GUST_PER_WIND, GUST_REACH, GrassCell,
  QUICK_GUST, RADIUS, SLOW_GUST, SLOW_GUST_SHARE, TREAD_EDGE, TREAD_PRESS, TREAD_PUSH, WIND_LEAN,
};

use super::blade_pixels::{GONE_BELOW_BLADE_PIXELS, WHOLE_FROM_BLADE_PIXELS};
use super::clump_fade::{FAR_KEPT, FAR_REACH_RADII, THIN_SHARE};
use crate::narrow::narrow;
use crate::shader_source::WgslConstant;

/// How rough a blade is to light, 0–1. Same value as the `roughness` of the material in
/// `renderer/grass/grass-material.js`, which `rules::grass` does not carry.
const GRASS_ROUGHNESS: f64 = 0.85;

/// The figures grass.wgsl places, fades, sways, treads and lights a clump by, as WGSL
/// `const` lines. Every one but the roughness and those of this folder's own rules
/// (`cover_fade`, `clump_fade`, `seen_share`) is `rules::grass`'s. `cell` is the size of
/// one cell of ground cover on the world's map, east and south.
pub(super) fn grass_constants(cell: GrassCell) -> Vec<WgslConstant> {
  let [_quick_rate, quick_east, quick_south] = QUICK_GUST;
  let [_slow_rate, slow_east] = SLOW_GUST;

  vec![
    WgslConstant::Vec2("CELL_METERS", [narrow(cell.width), narrow(cell.depth)]),
    WgslConstant::F32("GRASS_RADIUS", narrow(RADIUS)),
    WgslConstant::F32("FADE_FROM", narrow(FADE_FROM)),
    WgslConstant::F32("THIN_SHARE", narrow(THIN_SHARE)),
    WgslConstant::F32("FAR_KEPT", narrow(FAR_KEPT)),
    WgslConstant::F32("FAR_RADIUS", narrow(RADIUS * FAR_REACH_RADII)),
    WgslConstant::F32("GONE_BELOW_BLADE_PIXELS", narrow(GONE_BELOW_BLADE_PIXELS)),
    WgslConstant::F32("WHOLE_FROM_BLADE_PIXELS", narrow(WHOLE_FROM_BLADE_PIXELS)),
    WgslConstant::F32("BLADE_HEIGHT", narrow(BLADE_HEIGHT)),
    WgslConstant::F32("BLADE_WIDTH", narrow(BLADE_WIDTH)),
    // The rates of the two gusts are in the frame's own phases (`frame.gusts`).
    WgslConstant::Vec2("QUICK_GUST_WAVE", [narrow(quick_east), narrow(quick_south)]),
    WgslConstant::F32("SLOW_GUST_WAVE", narrow(slow_east)),
    WgslConstant::F32("SLOW_GUST_SHARE", narrow(SLOW_GUST_SHARE)),
    WgslConstant::Vec2("GUST_REACH", GUST_REACH.map(narrow)),
    WgslConstant::F32("GUST_PER_WIND", narrow(GUST_PER_WIND)),
    WgslConstant::F32("GUST_IN_STILL_AIR", narrow(GUST_IN_STILL_AIR)),
    WgslConstant::Vec2("WIND_LEAN", WIND_LEAN.map(narrow)),
    WgslConstant::Vec2("TREAD_EDGE", TREAD_EDGE.map(narrow)),
    WgslConstant::F32("TREAD_PUSH", narrow(TREAD_PUSH)),
    WgslConstant::F32("TREAD_PRESS", narrow(TREAD_PRESS)),
    WgslConstant::F32("GRASS_ROUGHNESS", narrow(GRASS_ROUGHNESS)),
  ]
}
