//! One character on screen.

/// One character of the overlay, laid out exactly as the instance buffer stores it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GlyphInstance {
  /// Top-left corner of the character's dark plate, in pixels from the picture's top-left.
  pub origin: [f32; 2],
  /// Side of one cell of the glyph, in pixels.
  pub cell: f32,
  /// The glyph's lit cells, as [`crate::glyph_bits`] gives them. 0 is a blank.
  pub bits: u32,
}

impl GlyphInstance {
  /// Where each field goes in the shader. The location numbers must match `GlyphInput` in
  /// overlay.wgsl.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32, 2 => Uint32];
}
