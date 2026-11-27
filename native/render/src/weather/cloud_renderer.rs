//! The cloud layer on the GPU.

use std::f64::consts::PI;

use rules::weather::{
  CLOUD_CLEAR_FROM, CLOUD_RADIUS, CLOUD_SOFT_EDGE, CLOUD_UNDERSIDE_DARK, CLOUD_UNDERSIDE_FROM,
  CLOUD_UNDERSIDE_FULL,
};

use super::weather_group::WEATHER_WGSL;
use super::weather_pipeline::{LAID_OVER, WeatherDrawn, weather_pipeline};
use crate::narrow::narrow;
use crate::scene::FRAME_WGSL;
use crate::shader_source::{WgslConstant, shader_module};
use crate::shadow::ShadowMaps;

/// How many triangles the disc is a fan of. Same value as the `48` of the `CircleGeometry`
/// in clouds.js.
const CLOUD_SEGMENTS: u32 = 48;

/// Corners of one triangle of the fan.
const TRIANGLE_CORNERS: u32 = 3;

/// The figures clouds.wgsl needs, each from its constant in `rules::weather`.
fn cloud_constants() -> Vec<WgslConstant> {
  vec![
    ShadowMaps::count_constant(),
    WgslConstant::F32("PI", narrow(PI)),
    WgslConstant::U32("CLOUD_SEGMENTS", CLOUD_SEGMENTS),
    WgslConstant::F32("CLOUD_RADIUS", narrow(CLOUD_RADIUS)),
    WgslConstant::F32("CLOUD_CLEAR_FROM", narrow(CLOUD_CLEAR_FROM)),
    WgslConstant::F32("CLOUD_SOFT_EDGE", narrow(CLOUD_SOFT_EDGE)),
    WgslConstant::F32("CLOUD_UNDERSIDE_FROM", narrow(CLOUD_UNDERSIDE_FROM)),
    WgslConstant::F32("CLOUD_UNDERSIDE_FULL", narrow(CLOUD_UNDERSIDE_FULL)),
    WgslConstant::F32("CLOUD_UNDERSIDE_DARK", narrow(CLOUD_UNDERSIDE_DARK)),
  ]
}

/// Draws the cloud layer: a disc over the camera, at the layer's height, laid over what is
/// behind it.
pub(super) struct CloudRenderer {
  /// Draws the disc.
  pipeline: wgpu::RenderPipeline,
}

impl CloudRenderer {
  /// Builds the pipeline, for groups laid out as `layout` says (the frame's, then the
  /// weather's).
  pub(super) fn new(device: &wgpu::Device, layout: &wgpu::PipelineLayout) -> Self {
    let shader = shader_module(
      device,
      "cloud shader",
      &cloud_constants(),
      &[FRAME_WGSL, WEATHER_WGSL, include_str!("clouds.wgsl")],
    );

    Self {
      pipeline: weather_pipeline(
        device,
        &WeatherDrawn {
          label: "cloud pipeline",
          shader: &shader,
          layout,
          buffers: &[],
          topology: wgpu::PrimitiveTopology::TriangleList,
          blend: LAID_OVER,
        },
      ),
    }
  }

  /// Draws the disc into `pass`, which must have the frame's group bound as group 0 and
  /// the weather's as group 1.
  pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    pass.set_pipeline(&self.pipeline);
    pass.draw(0..CLOUD_SEGMENTS * TRIANGLE_CORNERS, 0..1);
  }
}
