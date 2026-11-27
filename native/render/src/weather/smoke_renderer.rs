//! Chimney smoke on the GPU.

use super::puff_instance::PuffInstance;
use super::scene_smoke::SceneSmoke;
use super::weather_group::WEATHER_WGSL;
use super::weather_pipeline::{LAID_OVER, WeatherDrawn, weather_pipeline};
use crate::camera::Camera;
use crate::gpu::Gpu;
use crate::scene::{FRAME_WGSL, GLOSSY_WGSL, LIT_WGSL, gloss_constants};
use crate::shader_source::shader_module;
use crate::shadow::ShadowMaps;
use crate::water::InstanceBuffer;

/// Corners of a puff's card, sent as a triangle strip.
const CARD_CORNERS: u32 = 4;

/// Draws the puffs of chimney smoke, each laid over what is behind it.
pub(super) struct SmokeRenderer {
  /// Draws every puff.
  pipeline: wgpu::RenderPipeline,
  /// One [`PuffInstance`] for each puff the frame shows.
  puffs: InstanceBuffer,
}

impl SmokeRenderer {
  /// Builds the pipeline, for groups laid out as `layout` says (the frame's, then the
  /// weather's), and the instance buffer.
  pub(super) fn new(gpu: &Gpu, layout: &wgpu::PipelineLayout) -> Self {
    let device = &gpu.device;
    let mut constants = ShadowMaps::wgsl_constants();

    constants.extend(gloss_constants());

    let shader = shader_module(
      device,
      "smoke shader",
      &constants,
      &[
        FRAME_WGSL,
        LIT_WGSL,
        GLOSSY_WGSL,
        WEATHER_WGSL,
        include_str!("smoke.wgsl"),
      ],
    );

    Self {
      pipeline: weather_pipeline(
        device,
        &WeatherDrawn {
          label: "smoke pipeline",
          shader: &shader,
          layout,
          buffers: &[Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<PuffInstance>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &PuffInstance::ATTRIBUTES,
          })],
          topology: wgpu::PrimitiveTopology::TriangleStrip,
          blend: LAID_OVER,
        },
      ),
      puffs: InstanceBuffer::new::<PuffInstance>(gpu, "smoke puffs", 1),
    }
  }

  /// Sends the puffs of `smoke`, the chimneys' and the hearths' alike, to the GPU, each at
  /// its copy nearest `camera` on a map `map_meters` wide and deep; none when the smoke
  /// gives no shade.
  pub(super) fn prepare(
    &mut self,
    gpu: &Gpu,
    smoke: &SceneSmoke<'_>,
    camera: &Camera,
    map_meters: (f64, f64),
  ) {
    let puffs = if smoke.opacity > 0.0 {
      PuffInstance::shown(smoke.puffs.iter().chain(smoke.hearths), camera, map_meters)
    } else {
      Vec::new()
    };

    self.puffs.show(gpu, &puffs);
  }

  /// How many puffs the frame draws.
  pub(super) fn count(&self) -> u32 {
    self.puffs.count()
  }

  /// Draws the puffs into `pass`, which must have the frame's group bound as group 0 and
  /// the weather's as group 1.
  pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    if self.puffs.count() > 0 {
      pass.set_pipeline(&self.pipeline);
      pass.set_vertex_buffer(0, self.puffs.slice());
      pass.draw(0..CARD_CORNERS, 0..self.puffs.count());
    }
  }
}
