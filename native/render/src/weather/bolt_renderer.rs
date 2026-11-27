//! The bolt of a lightning strike on the GPU.

use rules::weather::KINKS;

use super::bolt_corners::bolt_corners;
use super::scene_bolt::SceneBolt;
use super::weather_group::WEATHER_WGSL;
use super::weather_pipeline::{ADDED, WeatherDrawn, weather_pipeline};
use crate::camera::Camera;
use crate::gpu::Gpu;
use crate::scene::FRAME_WGSL;
use crate::shader_source::shader_module;
use crate::shadow::ShadowMaps;

/// Corners of one ribbon: a pair for each point of its path, which is its start and one for
/// each of its kinks (`rules::weather::BOLT_POINTS`).
const RIBBON_CORNERS: u32 = 2 * (KINKS + 1);

/// The two ribbons of a bolt: the trunk and its fork.
const RIBBONS: u32 = 2;

/// Bytes of one corner: three floats.
const CORNER_BYTES: wgpu::BufferAddress = size_of::<[f32; 3]>() as wgpu::BufferAddress;

/// Draws the bolt of the last strike, light added to the picture.
pub(super) struct BoltRenderer {
  /// Draws both ribbons.
  pipeline: wgpu::RenderPipeline,
  /// The corners of both ribbons, written again each frame the bolt shows.
  corners: wgpu::Buffer,
  /// Whether this frame shows a bolt.
  shown: bool,
}

impl BoltRenderer {
  /// Builds the pipeline, for groups laid out as `layout` says (the frame's, then the
  /// weather's), and the buffer of corners.
  pub(super) fn new(gpu: &Gpu, layout: &wgpu::PipelineLayout) -> Self {
    let device = &gpu.device;
    let shader = shader_module(
      device,
      "bolt shader",
      &[ShadowMaps::count_constant()],
      &[FRAME_WGSL, WEATHER_WGSL, include_str!("bolt.wgsl")],
    );

    Self {
      pipeline: weather_pipeline(
        device,
        &WeatherDrawn {
          label: "bolt pipeline",
          shader: &shader,
          layout,
          buffers: &[Some(wgpu::VertexBufferLayout {
            array_stride: CORNER_BYTES,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3],
          })],
          topology: wgpu::PrimitiveTopology::TriangleStrip,
          blend: ADDED,
        },
      ),
      corners: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("bolt corners"),
        size: CORNER_BYTES * wgpu::BufferAddress::from(RIBBON_CORNERS * RIBBONS),
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
      }),
      shown: false,
    }
  }

  /// Sends the bolt of this frame to the GPU, seen from `camera` on a map `map_meters`
  /// wide and deep; nothing when there is none or it gives no light.
  pub(super) fn prepare(
    &mut self,
    gpu: &Gpu,
    bolt: Option<&SceneBolt<'_>>,
    camera: &Camera,
    map_meters: (f64, f64),
  ) {
    self.shown = false;

    if let Some(bolt) = bolt.filter(|bolt| bolt.opacity > 0.0) {
      let corners = bolt_corners(bolt, camera, map_meters);

      // Two ribbons of `KINKS + 1` points, two corners each, fill the buffer exactly.
      gpu
        .queue
        .write_buffer(&self.corners, 0, bytemuck::cast_slice(&corners));
      self.shown = true;
    }
  }

  /// Draws the bolt into `pass`, which must have the frame's group bound as group 0 and
  /// the weather's as group 1.
  pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    if self.shown {
      pass.set_pipeline(&self.pipeline);
      // `slice(..)` of a whole buffer cannot be out of bounds.
      pass.set_vertex_buffer(0, self.corners.slice(..));

      for ribbon in 0..RIBBONS {
        pass.draw(ribbon * RIBBON_CORNERS..(ribbon + 1) * RIBBON_CORNERS, 0..1);
      }
    }
  }
}
