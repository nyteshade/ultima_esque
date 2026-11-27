//! The rainbow on the GPU.

use std::f64::consts::PI;

use rules::color::srgb_to_linear;
use rules::weather::{BOW_REACH, BOW_RINGS, bow_color, bow_edges};

use super::weather_group::WEATHER_WGSL;
use super::weather_pipeline::{ADDED, WeatherDrawn, weather_pipeline};
use crate::narrow::narrow;
use crate::scene::FRAME_WGSL;
use crate::shader_source::{WgslConstant, shader_module};
use crate::shadow::ShadowMaps;

/// How many quads go round the ring. Same value as the `96` of the `RingGeometry` in
/// rainbow.js.
const BOW_SEGMENTS: u32 = 96;

/// Corners of one quad of the ring, as two triangles.
const QUAD_CORNERS: u32 = 6;

/// A direction toward the bow's middle more upright than this, as the upward part of its
/// unit vector, takes the ring's sideways from the east instead of from the upright, which
/// it nearly lies along. Any figure well short of 1 does: a bow only stands while the sun
/// is under `rules::weather::SUN_BELOW`, so its middle is never so steep.
const BOW_NEARLY_UPRIGHT: f32 = 0.99;

/// The colour at each of the ring's circles from its inner edge to its outer, in linear
/// light: `bow_color` at each, as rainbow.js colours the corners of its rings, black at
/// both edges so the bow fades out.
fn ring_colors() -> Vec<[f64; 3]> {
  (0..=BOW_RINGS)
    .map(|ring| srgb_to_linear(bow_color(f64::from(ring) / f64::from(BOW_RINGS))))
    .collect()
}

/// The figures bow.wgsl needs.
fn bow_constants() -> Vec<WgslConstant> {
  let [inner, outer] = bow_edges();

  vec![
    ShadowMaps::count_constant(),
    WgslConstant::F32("PI", narrow(PI)),
    WgslConstant::F32("BOW_REACH", narrow(BOW_REACH)),
    WgslConstant::Vec2("BOW_EDGES", [narrow(inner), narrow(outer)]),
    WgslConstant::U32("BOW_SEGMENTS", BOW_SEGMENTS),
    WgslConstant::U32("BOW_RINGS", BOW_RINGS),
    WgslConstant::F32("BOW_NEARLY_UPRIGHT", BOW_NEARLY_UPRIGHT),
    WgslConstant::Triples("BOW_RING_COLORS", ring_colors()),
  ]
}

/// Draws the rainbow, light added to the picture.
pub(super) struct BowRenderer {
  /// Draws the ring.
  pipeline: wgpu::RenderPipeline,
}

impl BowRenderer {
  /// Builds the pipeline, for groups laid out as `layout` says (the frame's, then the
  /// weather's).
  pub(super) fn new(device: &wgpu::Device, layout: &wgpu::PipelineLayout) -> Self {
    let shader = shader_module(
      device,
      "bow shader",
      &bow_constants(),
      &[FRAME_WGSL, WEATHER_WGSL, include_str!("bow.wgsl")],
    );

    Self {
      pipeline: weather_pipeline(
        device,
        &WeatherDrawn {
          label: "bow pipeline",
          shader: &shader,
          layout,
          buffers: &[],
          topology: wgpu::PrimitiveTopology::TriangleList,
          blend: ADDED,
        },
      ),
    }
  }

  /// Draws the ring into `pass`, which must have the frame's group bound as group 0 and the
  /// weather's as group 1.
  pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    pass.set_pipeline(&self.pipeline);
    pass.draw(0..BOW_SEGMENTS * BOW_RINGS * QUAD_CORNERS, 0..1);
  }
}
