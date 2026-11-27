//! The flames of the frame's lamps on the GPU.

use super::flame_constants::flame_constants;
use crate::gpu::Gpu;
use crate::scene::{DepthBuffer, FRAME_WGSL, FrameUniform, HdrTarget, MOST_LAMPS};
use crate::shader_source::shader_module;
use crate::shadow::ShadowMaps;

/// Corners of a flame's card, sent as a triangle strip.
const CARD_CORNERS: u32 = 4;

/// Draws a flame at each of the frame's lamps that has one. The lamps are the frame's own
/// list on the GPU (`LightList`), read by the instance's number, so nothing more is sent:
/// a card for every place in the list, and the shader leaves out the places past this
/// frame's count and the lamps with no flame.
pub(crate) struct FlameRenderer {
  /// Draws the flames, as light added to the picture.
  pipeline: wgpu::RenderPipeline,
}

impl FlameRenderer {
  /// Builds the pipeline, for the frame's group as `frame` lays it out.
  pub(crate) fn new(gpu: &Gpu, frame: &FrameUniform) -> Self {
    let device = &gpu.device;
    let mut constants = vec![ShadowMaps::count_constant()];

    constants.extend(flame_constants());

    let shader = shader_module(
      device,
      "flame shader",
      &constants,
      &[FRAME_WGSL, include_str!("flame.wgsl")],
    );
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      label: Some("flame pipeline"),
      bind_group_layouts: &[Some(&frame.layout)],
      immediate_size: 0,
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
      label: Some("flame pipeline"),
      layout: Some(&layout),
      vertex: wgpu::VertexState {
        module: &shader,
        entry_point: Some("vs_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        buffers: &[],
      },
      fragment: Some(wgpu::FragmentState {
        module: &shader,
        entry_point: Some("fs_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        targets: &[Some(wgpu::ColorTargetState {
          format: HdrTarget::FORMAT,
          blend: Some(wgpu::BlendState::ADDITIVE),
          write_mask: wgpu::ColorWrites::ALL,
        })],
      }),
      primitive: wgpu::PrimitiveState {
        topology: wgpu::PrimitiveTopology::TriangleStrip,
        cull_mode: None,
        ..Default::default()
      },
      depth_stencil: Some(DepthBuffer::seen_through()),
      multisample: HdrTarget::multisample(),
      multiview_mask: None,
      cache: None,
    });

    Self { pipeline }
  }

  /// Draws the flames into `pass`, which must already have the frame's group bound as
  /// group 0 and hold the depth of everything solid. `lamps` is how many lamps the frame
  /// lights with; with none, nothing is drawn.
  pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, lamps: u32) {
    if lamps == 0 {
      return;
    }

    pass.set_pipeline(&self.pipeline);
    // Every place of the list is drawn: the shader knows the frame's count.
    pass.draw(
      0..CARD_CORNERS,
      0..lamps.min(u32::try_from(MOST_LAMPS).unwrap_or(u32::MAX)),
    );
  }
}
