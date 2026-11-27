//! Shooting stars on the GPU.

use rules::weather::{STREAK_LENGTH, STREAK_WIDTH};

use super::weather_group::WEATHER_WGSL;
use super::weather_pipeline::{ADDED, WeatherDrawn, weather_pipeline};
use crate::narrow::narrow;
use crate::scene::FRAME_WGSL;
use crate::shader_source::{WgslConstant, shader_module};
use crate::shadow::ShadowMaps;

/// Corners of the streak, sent as a triangle strip.
const STREAK_CORNERS: u32 = 4;

/// Draws the streak of a shooting star, light added to the picture.
pub(super) struct MeteorRenderer {
  /// Draws the streak.
  pipeline: wgpu::RenderPipeline,
}

impl MeteorRenderer {
  /// Builds the pipeline, for groups laid out as `layout` says (the frame's, then the
  /// weather's).
  pub(super) fn new(device: &wgpu::Device, layout: &wgpu::PipelineLayout) -> Self {
    let shader = shader_module(
      device,
      "meteor shader",
      &[
        ShadowMaps::count_constant(),
        WgslConstant::F32("STREAK_LENGTH", narrow(STREAK_LENGTH)),
        WgslConstant::F32("STREAK_WIDTH", narrow(STREAK_WIDTH)),
      ],
      &[FRAME_WGSL, WEATHER_WGSL, include_str!("meteor.wgsl")],
    );

    Self {
      pipeline: weather_pipeline(
        device,
        &WeatherDrawn {
          label: "meteor pipeline",
          shader: &shader,
          layout,
          buffers: &[],
          topology: wgpu::PrimitiveTopology::TriangleStrip,
          blend: ADDED,
        },
      ),
    }
  }

  /// Draws the streak into `pass`, which must have the frame's group bound as group 0 and
  /// the weather's as group 1.
  pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    pass.set_pipeline(&self.pipeline);
    pass.draw(0..STREAK_CORNERS, 0..1);
  }
}
