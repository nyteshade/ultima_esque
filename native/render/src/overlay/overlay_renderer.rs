//! The overlay's characters on the GPU.

use super::digit_font::{GLYPH_COLUMNS, GLYPH_ROWS};
use super::glyph_instance::GlyphInstance;
use super::layout_text::{GLYPH_MARGIN, MOST_GLYPHS, layout_text};
use crate::gpu::Gpu;
use crate::scene::{FRAME_WGSL, FrameUniform};
use crate::shader_source::{WgslConstant, shader_module};
use crate::shadow::ShadowMaps;

/// Brightness of a lit cell, 0–1: white, the most contrast against the plate.
const INK: f32 = 1.0;

/// Brightness of the plate behind the figures, 0–1: black, so the figures read over bright
/// sky and dark ground alike.
const PAPER: f32 = 0.0;

/// Corners of the quad each character is drawn as, sent as a triangle strip.
const QUAD_CORNERS: u32 = 4;

/// Draws lines of figures over the picture's top-left corner.
pub(crate) struct OverlayRenderer {
  /// The shader and fixed-function state the characters are drawn with.
  pipeline: wgpu::RenderPipeline,
  /// One [`GlyphInstance`] per character; room for `MOST_GLYPHS`.
  glyphs: wgpu::Buffer,
  /// How many characters are shown.
  glyph_count: u32,
}

impl OverlayRenderer {
  /// Builds the pipeline and an empty character buffer. Nothing is shown until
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
        WgslConstant::U32("GLYPH_MARGIN", GLYPH_MARGIN),
        WgslConstant::F32("OVERLAY_INK", INK),
        WgslConstant::F32("OVERLAY_PAPER", PAPER),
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
            array_stride: size_of::<GlyphInstance>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &GlyphInstance::ATTRIBUTES,
          })],
        },
        fragment: Some(wgpu::FragmentState {
          module: &shader,
          entry_point: Some("fs_main"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          targets: &[Some(target_format.into())],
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
    let glyphs = gpu.device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("overlay glyphs"),
      size: (MOST_GLYPHS * size_of::<GlyphInstance>()) as wgpu::BufferAddress,
      usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });

    Self {
      pipeline,
      glyphs,
      glyph_count: 0,
    }
  }

  /// Replaces what the overlay shows with `lines`, sized for a picture `picture_height`
  /// pixels tall. No lines shows nothing.
  pub(crate) fn show(&mut self, gpu: &Gpu, lines: &[&str], picture_height: u32) {
    // `layout_text` returns at most `MOST_GLYPHS` instances, which is what the buffer holds.
    let glyphs = layout_text(lines, picture_height);

    if !glyphs.is_empty() {
      gpu
        .queue
        .write_buffer(&self.glyphs, 0, bytemuck::cast_slice(&glyphs));
    }

    self.glyph_count = u32::try_from(glyphs.len()).unwrap_or(0);
  }

  /// Draws the characters into `pass`, which must already have the frame uniform bound as
  /// group 0.
  pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
    if self.glyph_count == 0 {
      return;
    }

    pass.set_pipeline(&self.pipeline);
    // `slice(..)` of a whole buffer cannot be out of bounds, and the buffer is never empty.
    pass.set_vertex_buffer(0, self.glyphs.slice(..));
    pass.draw(0..QUAD_CORNERS, 0..self.glyph_count);
  }
}
