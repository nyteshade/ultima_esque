//! The fixed figures of the shore in the ground's shader, each from its constant in
//! `rules::shore`.

use rules::shore::{
  CAUSTIC_DEPTHS, CAUSTIC_LINE, CAUSTIC_SHALLOWS, CAUSTIC_STRENGTH, DAMP_RANGE, DAMP_STRENGTH,
  FOAM_BREAKS_GAIN, FOAM_BREAKS_MEAN, FOAM_COLOR, FOAM_EDGE, FOAM_SHOWS, FOAM_STRENGTH,
  GROUND_ROUGHNESS, LAP_MEAN, LAP_REACH, caustic_spans, foam_breaks_span, foam_heights, lap_wave,
};
use rules::tide_height::TIDE_REACH;

use crate::narrow::narrow;
use crate::shader_source::WgslConstant;
use crate::water::SeaFigures;

/// The figures terrain.wgsl needs for the shore of the sea `figures` describes besides
/// those of `sea_constants`, as WGSL `const` lines. The names are the constants' own, so a
/// reader can find each in `rules`.
pub(super) fn shore_constants(figures: &SeaFigures) -> Vec<WgslConstant> {
  let (width, depth) = figures.map_meters;
  let (across, down) = (caustic_spans(width), caustic_spans(depth));
  let [red, green, blue] = FOAM_COLOR;

  vec![
    WgslConstant::F32("GROUND_ROUGHNESS", narrow(GROUND_ROUGHNESS)),
    WgslConstant::Vec2("LAP_WAVE", lap_wave(width, depth).map(narrow)),
    WgslConstant::F32("LAP_REACH", narrow(LAP_REACH)),
    WgslConstant::F32("LAP_MEAN", narrow(LAP_MEAN)),
    WgslConstant::Vec2("FOAM_EDGE", FOAM_EDGE.map(narrow)),
    WgslConstant::Vec2("FOAM_SHOWS", FOAM_SHOWS.map(narrow)),
    WgslConstant::Vec2("FOAM_HEIGHTS", foam_heights().map(narrow)),
    WgslConstant::Vec3("FOAM_COLOR", [narrow(red), narrow(green), narrow(blue)]),
    WgslConstant::F32("FOAM_STRENGTH", narrow(FOAM_STRENGTH)),
    WgslConstant::Vec2(
      "FOAM_BREAKS_SPAN",
      [
        narrow(foam_breaks_span(width)),
        narrow(foam_breaks_span(depth)),
      ],
    ),
    WgslConstant::F32("FOAM_BREAKS_MEAN", narrow(FOAM_BREAKS_MEAN)),
    WgslConstant::F32("FOAM_BREAKS_GAIN", narrow(FOAM_BREAKS_GAIN)),
    WgslConstant::Vec2("DAMP_RANGE", DAMP_RANGE.map(narrow)),
    WgslConstant::F32("DAMP_STRENGTH", narrow(DAMP_STRENGTH)),
    WgslConstant::F32("TIDE_REACH", narrow(TIDE_REACH)),
    WgslConstant::Pairs(
      "CAUSTIC_SPANS",
      across
        .into_iter()
        .zip(down)
        .map(|(across, down)| [across, down])
        .collect(),
    ),
    WgslConstant::F32("CAUSTIC_LINE", narrow(CAUSTIC_LINE)),
    WgslConstant::Vec2("CAUSTIC_SHALLOWS", CAUSTIC_SHALLOWS.map(narrow)),
    WgslConstant::Vec2("CAUSTIC_DEPTHS", CAUSTIC_DEPTHS.map(narrow)),
    WgslConstant::F32("CAUSTIC_STRENGTH", narrow(CAUSTIC_STRENGTH)),
  ]
}
