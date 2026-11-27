//! The aurora on the GPU.

use rules::color::srgb_to_linear;
use rules::weather::CURTAINS;
use wgpu::util::DeviceExt;

use super::aurora_vertex::AuroraVertex;
use super::weather_group::WEATHER_WGSL;
use super::weather_pipeline::{ADDED, WeatherDrawn, weather_pipeline};
use crate::scene::FRAME_WGSL;
use crate::shader_source::{WgslConstant, shader_module};
use crate::shadow::ShadowMaps;

/// How much of a curtain's length its light fades in over at either end, so that it has no
/// hard edge where it stops: a fifth, 720 m of its 3600, which at 2.3 km and more off is
/// wide enough on the sky to read as a fade and leaves the curtain three fifths of its
/// length at full light. The browser version's curtains end square, which shows as a sharp
/// upright line where one stands in front of another.
const CURTAIN_END_FADE: f32 = 0.2;

/// Draws the aurora's curtains, light added to the picture.
pub(super) struct AuroraRenderer {
  /// Draws every curtain.
  pipeline: wgpu::RenderPipeline,
  /// The corners of every curtain, made once: the curtains follow the eye and only their
  /// brightness and their rays change.
  corners: wgpu::Buffer,
  /// How many corners there are.
  corner_count: u32,
}

impl AuroraRenderer {
  /// Builds the pipeline, for groups laid out as `layout` says (the frame's, then the
  /// weather's), and the curtains.
  pub(super) fn new(device: &wgpu::Device, layout: &wgpu::PipelineLayout) -> Self {
    let colors = CURTAINS
      .iter()
      .map(|curtain| srgb_to_linear(curtain.color))
      .collect();
    let shader = shader_module(
      device,
      "aurora shader",
      &[
        ShadowMaps::count_constant(),
        WgslConstant::Triples("AURORA_COLORS", colors),
        WgslConstant::F32("CURTAIN_END_FADE", CURTAIN_END_FADE),
      ],
      &[FRAME_WGSL, WEATHER_WGSL, include_str!("aurora.wgsl")],
    );
    let corners = AuroraVertex::curtains();

    Self {
      pipeline: weather_pipeline(
        device,
        &WeatherDrawn {
          label: "aurora pipeline",
          shader: &shader,
          layout,
          buffers: &[Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<AuroraVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &AuroraVertex::ATTRIBUTES,
          })],
          topology: wgpu::PrimitiveTopology::TriangleList,
          blend: ADDED,
        },
      ),
      corners: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("aurora curtains"),
        contents: bytemuck::cast_slice(&corners),
        usage: wgpu::BufferUsages::VERTEX,
      }),
      // Three curtains of sixty strips of six corners: the count fits any integer type.
      corner_count: u32::try_from(corners.len()).unwrap_or(0),
    }
  }

  /// Draws the curtains into `pass`, which must have the frame's group bound as group 0 and
  /// the weather's as group 1.
  pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    if self.corner_count > 0 {
      pass.set_pipeline(&self.pipeline);
      // `slice(..)` of a whole buffer cannot be out of bounds, and it is not empty.
      pass.set_vertex_buffer(0, self.corners.slice(..));
      pass.draw(0..self.corner_count, 0..1);
    }
  }
}
