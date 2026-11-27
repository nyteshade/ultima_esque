//! The overlay's panels of text on the GPU.

use super::glyph_font::{GLYPH_COLUMNS, GLYPH_ROWS};
use super::layout_panels::layout_panels;
use super::overlay_quad::OverlayQuad;
use super::text_panel::TextPanel;
use crate::gpu::Gpu;
use crate::scene::{FRAME_WGSL, FrameUniform};
use crate::shader_source::{WgslConstant, shader_module};
use crate::shadow::ShadowMaps;

/// Corners of each quad, sent as a triangle strip.
const QUAD_CORNERS: u32 = 4;

/// Quads the buffer first has room for: a full readout of ten lines of about fifty
/// characters and a wrapped help line, with room to spare. It grows when more are shown.
const FIRST_ROOM: usize = 1024;

/// Plates and ink are laid over the picture by their own opacity; the picture's alpha,
/// which the window composites by, is kept as it is.
const OVER: wgpu::BlendState = wgpu::BlendState {
  color: wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::SrcAlpha,
    dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
    operation: wgpu::BlendOperation::Add,
  },
  alpha: wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::Zero,
    dst_factor: wgpu::BlendFactor::One,
    operation: wgpu::BlendOperation::Add,
  },
};

/// Draws panels of text over the picture.
pub(crate) struct OverlayRenderer {
  /// The shader and fixed-function state the quads are drawn with.
  pipeline: wgpu::RenderPipeline,
  /// One [`OverlayQuad`] per plate and per character.
  quads: wgpu::Buffer,
  /// How many quads the buffer has room for.
  room: usize,
  /// How many quads are shown.
  quad_count: u32,
}

impl OverlayRenderer {
  /// The buffer the quads are kept in, with room for `room` of them.
  fn buffer(gpu: &Gpu, room: usize) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("overlay quads"),
      size: (room.max(1) * size_of::<OverlayQuad>()) as wgpu::BufferAddress,
      usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    })
  }

  /// Builds the pipeline and an empty buffer. Nothing is shown until
  /// [`OverlayRenderer::show`].
  pub(crate) fn new(gpu: &Gpu, frame: &FrameUniform, target_format: wgpu::TextureFormat) -> Self {
    let shader = shader_module(
      &gpu.device,
      "overlay shader",
      &[
        // Frame.wgsl declares the shadow maps by their number.
        ShadowMaps::count_constant(),
        WgslConstant::U32("GLYPH_COLUMNS", GLYPH_COLUMNS),
        WgslConstant::U32("GLYPH_ROWS", GLYPH_ROWS),
      ],
      &[FRAME_WGSL, include_str!("overlay.wgsl")],
    );
    let layout = gpu
      .device
      .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("overlay layout"),
        bind_group_layouts: &[Some(&frame.layout)],
        immediate_size: 0,
      });
    let pipeline = gpu
      .device
      .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("overlay pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
          module: &shader,
          entry_point: Some("vs_main"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          buffers: &[Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<OverlayQuad>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &OverlayQuad::ATTRIBUTES,
          })],
        },
        fragment: Some(wgpu::FragmentState {
          module: &shader,
          entry_point: Some("fs_main"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          targets: &[Some(wgpu::ColorTargetState {
            format: target_format,
            blend: Some(OVER),
            write_mask: wgpu::ColorWrites::ALL,
          })],
        }),
        // A flat quad facing the viewer either way round: nothing is culled.
        primitive: wgpu::PrimitiveState {
          topology: wgpu::PrimitiveTopology::TriangleStrip,
          cull_mode: None,
          ..Default::default()
        },
        // Drawn in the frame's last pass, which has no depth: over everything.
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
      });

    Self {
      pipeline,
      quads: Self::buffer(gpu, FIRST_ROOM),
      room: FIRST_ROOM,
      quad_count: 0,
    }
  }

  /// Replaces what the overlay shows with `panels`, laid out for a picture `width` by
  /// `height` pixels on a display of `scale` pixels per CSS pixel (`layout_panels`). No
  /// panels shows nothing.
  pub(crate) fn show(
    &mut self,
    gpu: &Gpu,
    panels: &[TextPanel],
    width: u32,
    height: u32,
    scale: f64,
  ) {
    let quads = layout_panels(panels, width, height, scale);

    if quads.len() > self.room {
      // Twice what is needed, so that a readout that grows by a line or two does not make
      // a new buffer every time it is written.
      self.room = quads.len() * 2;
      self.quads = Self::buffer(gpu, self.room);
    }

    if !quads.is_empty() {
      gpu
        .queue
        .write_buffer(&self.quads, 0, bytemuck::cast_slice(&quads));
    }

    self.quad_count = u32::try_from(quads.len()).unwrap_or(0);
  }

  /// Draws the panels into `pass`, which must already have the frame uniform bound as
  /// group 0.
  pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    if self.quad_count == 0 {
      return;
    }

    pass.set_pipeline(&self.pipeline);
    // `slice(..)` of a whole buffer cannot be out of bounds, and the buffer is never empty.
    pass.set_vertex_buffer(0, self.quads.slice(..));
    pass.draw(0..QUAD_CORNERS, 0..self.quad_count);
  }
}
