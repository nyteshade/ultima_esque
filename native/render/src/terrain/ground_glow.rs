//! The light molten ground gives off.

use rules::color::Rgb;

use crate::narrow::narrow;
use crate::shader_source::WgslConstant;

/// Colour of the glow of molten ground, in linear light. Same value as
/// `vec3(1, 0.32, 0.06)` of `emissiveNode` in ground-material.js.
const GLOW_COLOR: Rgb = [1.0, 0.32, 0.06];

/// How bright the glow is where the ground glows fully, as a multiple of its colour.
/// Same value as the `2.2` of `emissiveNode`.
const GLOW_STRENGTH: f64 = 2.2;

/// The light ground that glows fully gives off, as the WGSL `const` terrain.wgsl reads:
/// the colour times its strength. The share of it a point gives off is the last part of
/// `rules::GroundCover::surface`.
pub(super) fn glow_constant() -> WgslConstant {
  WgslConstant::Vec3(
    "GROUND_GLOW",
    GLOW_COLOR.map(|part| narrow(part * GLOW_STRENGTH)),
  )
}
