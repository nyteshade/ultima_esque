//! The fixed figures of the water's shaders, each from its constant in `rules`.

use rules::color::srgb_to_linear;
use rules::sea_ice::{FLOE_EDGE_WIDTH, FLOE_EDGES, FLOE_FADE_IN, FLOE_WEIGHTS, floe_spans};
use rules::textures::CLOUD_SHADE_TEXELS;
use rules::water_surface::{
  CLEARER_STRAIGHT_DOWN, GLANCE_POWER, ICE_COLOR, ICE_ROUGHNESS, OPACITY_AT_A_GLANCE, SKY_SHARE,
};
use rules::{BUBBLE_COLOR, BUBBLE_OPACITY, BUBBLE_ROUGHNESS, RING_LIFT};

use super::sea_figures::SeaFigures;
use crate::narrow::narrow;
use crate::shader_source::WgslConstant;

/// A texel of the map of broken patches holds the pattern at its corner and is read at its
/// middle: this share of a texel further on. Same value as the `0.5` of `toCorner` in
/// water.js.
const TEXEL_MIDDLE: f64 = 0.5;

/// Three doubles as the three floats a shader reads.
fn floats([x, y, z]: [f64; 3]) -> [f32; 3] {
  [narrow(x), narrow(y), narrow(z)]
}

/// The figures water.wgsl needs for the sea `figures` describes besides those of
/// `sea_constants`, as WGSL `const` lines. The names are the constants' own, so a reader
/// can find each in `rules`.
pub(super) fn water_constants(figures: &SeaFigures) -> Vec<WgslConstant> {
  let (width, depth) = figures.map_meters;
  let (across, along) = (floe_spans(width), floe_spans(depth));

  vec![
    WgslConstant::Vec2("WAVE_TILE", figures.wave_tile.map(narrow)),
    WgslConstant::F32("GLANCE_POWER", narrow(GLANCE_POWER)),
    WgslConstant::F32("SKY_SHARE", narrow(SKY_SHARE)),
    WgslConstant::Vec3("WATER_COLOR", floats(figures.color)),
    WgslConstant::F32("WATER_OPACITY", narrow(figures.opacity)),
    WgslConstant::F32("CLEARER_STRAIGHT_DOWN", narrow(CLEARER_STRAIGHT_DOWN)),
    WgslConstant::F32("OPACITY_AT_A_GLANCE", narrow(OPACITY_AT_A_GLANCE)),
    WgslConstant::Pairs(
      "FLOE_SPANS",
      across
        .into_iter()
        .zip(along)
        .map(|(across, along)| [across, along])
        .collect(),
    ),
    WgslConstant::Floats("FLOE_WEIGHTS", FLOE_WEIGHTS.to_vec()),
    WgslConstant::Vec2("FLOE_EDGES", FLOE_EDGES.map(narrow)),
    WgslConstant::F32("FLOE_EDGE_WIDTH", narrow(FLOE_EDGE_WIDTH)),
    WgslConstant::F32("FLOE_FADE_IN", narrow(FLOE_FADE_IN)),
    WgslConstant::F32(
      "FLOE_HALF_TEXEL",
      narrow(TEXEL_MIDDLE / f64::from(CLOUD_SHADE_TEXELS)),
    ),
    WgslConstant::Vec3("ICE_COLOR", floats(ICE_COLOR)),
    WgslConstant::F32("ICE_ROUGHNESS", narrow(ICE_ROUGHNESS)),
  ]
}

/// The figure rings.wgsl needs besides those of `sea_constants`, as a WGSL `const` line.
pub(super) fn ring_constants() -> Vec<WgslConstant> {
  vec![WgslConstant::F32("RING_LIFT", narrow(RING_LIFT))]
}

/// The figures bubbles.wgsl needs, as WGSL `const` lines.
pub(super) fn bubble_constants() -> Vec<WgslConstant> {
  vec![
    WgslConstant::Vec3("BUBBLE_COLOR", floats(srgb_to_linear(BUBBLE_COLOR))),
    WgslConstant::F32("BUBBLE_ROUGHNESS", narrow(BUBBLE_ROUGHNESS)),
    WgslConstant::F32("BUBBLE_OPACITY", narrow(BUBBLE_OPACITY)),
  ]
}
