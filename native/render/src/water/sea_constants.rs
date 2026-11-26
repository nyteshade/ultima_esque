//! The fixed figures of where the sea's surface stands, as every shader that includes
//! sea.wgsl reads them, each from its constant in `rules`.

use rules::sea_ice::{EQUATOR, ICE_FROM, ICE_FULL, LATITUDE_SPAN};
use rules::water_surface::SWELL_HEIGHT;

use super::sea_figures::SeaFigures;
use crate::narrow::narrow;
use crate::shader_source::WgslConstant;

/// The figures sea.wgsl needs for the sea `figures` describes, as WGSL `const` lines: the
/// map's size, mean sea level, where the ice begins and is whole, the swell's waves and the
/// cells of the grid the surface is drawn as. The names are the constants' own, so a reader
/// can find each in `rules`. The shaders of the ground, the water and the rings all take
/// these, so all three place the surface by the same numbers.
pub(crate) fn sea_constants(figures: &SeaFigures) -> Vec<WgslConstant> {
  let (width, depth) = figures.map_meters;

  vec![
    WgslConstant::Vec2("MAP_METERS", [narrow(width), narrow(depth)]),
    WgslConstant::F32("SEA_LEVEL_METERS", narrow(figures.sea_level_meters)),
    WgslConstant::F32("EQUATOR", narrow(EQUATOR)),
    WgslConstant::F32("LATITUDE_SPAN", narrow(LATITUDE_SPAN)),
    WgslConstant::F32("ICE_FROM", narrow(ICE_FROM)),
    WgslConstant::F32("ICE_FULL", narrow(ICE_FULL)),
    WgslConstant::Triples(
      "SWELL_WAVES",
      figures
        .swell
        .iter()
        .map(|wave| [wave.east, wave.south, wave.weight])
        .collect(),
    ),
    WgslConstant::F32("SWELL_HEIGHT", narrow(SWELL_HEIGHT)),
    WgslConstant::Vec2(
      "WATER_CELL",
      [narrow(figures.grid.across), narrow(figures.grid.along)],
    ),
  ]
}
