//! Rain, snow and blown dust on the GPU.

use rules::weather::DROP_COUNT;

use super::drop_instance::DropInstance;
use super::scene_falling::SceneFalling;
use super::weather_group::WEATHER_WGSL;
use super::weather_pipeline::{LAID_OVER, WeatherDrawn, weather_pipeline};
use crate::camera::Camera;
use crate::gpu::Gpu;
use crate::scene::FRAME_WGSL;
use crate::shader_source::{WgslConstant, shader_module};
use crate::shadow::ShadowMaps;
use crate::water::InstanceBuffer;

/// The stops of the soft round spot painted on each drop's card: how far out from its
/// middle, as a share of the card's half width, and how solid it is there. Same values as
/// the colour stops of `createDropTexture` in precipitation.js (white at 0, at 0.9 by 0.55,
/// clear at 1).
const DROP_SPOT: [[f64; 2]; 3] = [[0.0, 1.0], [0.55, 0.9], [1.0, 0.0]];

/// Corners of a drop's card, sent as a triangle strip.
const CARD_CORNERS: u32 = 4;

/// Draws the drops or flakes of a frame round the eye, each a card laid over what is
/// behind it.
pub(super) struct PrecipitationRenderer {
  /// Draws every card.
  pipeline: wgpu::RenderPipeline,
  /// One [`DropInstance`] for each drop the frame shows.
  drops: InstanceBuffer,
}

impl PrecipitationRenderer {
  /// Builds the pipeline, for groups laid out as `layout` says (the frame's, then the
  /// weather's), and the instance buffer, with room for the most drops there are at once.
  pub(super) fn new(gpu: &Gpu, layout: &wgpu::PipelineLayout) -> Self {
    let device = &gpu.device;
    let shader = shader_module(
      device,
      "precipitation shader",
      &[
        ShadowMaps::count_constant(),
        WgslConstant::Pairs("DROP_SPOT", DROP_SPOT.to_vec()),
      ],
      &[FRAME_WGSL, WEATHER_WGSL, include_str!("precipitation.wgsl")],
    );

    Self {
      pipeline: weather_pipeline(
        device,
        &WeatherDrawn {
          label: "precipitation pipeline",
          shader: &shader,
          layout,
          buffers: &[Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<DropInstance>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &DropInstance::ATTRIBUTES,
          })],
          topology: wgpu::PrimitiveTopology::TriangleStrip,
          blend: LAID_OVER,
        },
      ),
      drops: InstanceBuffer::new::<DropInstance>(gpu, "drops", DROP_COUNT),
    }
  }

  /// Sends the drops of `falling` to the GPU, each at its copy nearest `camera` on a map
  /// `map_meters` wide and deep; none when nothing falls.
  pub(super) fn prepare(
    &mut self,
    gpu: &Gpu,
    falling: Option<&SceneFalling<'_>>,
    camera: &Camera,
    map_meters: (f64, f64),
  ) {
    let drops = falling.map_or_else(Vec::new, |falling| {
      DropInstance::shown(falling.drops, camera, map_meters)
    });

    self.drops.show(gpu, &drops);
  }

  /// How many drops the frame draws.
  pub(super) fn count(&self) -> u32 {
    self.drops.count()
  }

  /// Draws the drops into `pass`, which must have the frame's group bound as group 0 and
  /// the weather's as group 1.
  pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    if self.drops.count() > 0 {
      pass.set_pipeline(&self.pipeline);
      pass.set_vertex_buffer(0, self.drops.slice());
      pass.draw(0..CARD_CORNERS, 0..self.drops.count());
    }
  }
}
