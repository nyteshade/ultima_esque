//! One rectangle of the overlay: a panel's plate or one character on it.

/// One rectangle drawn over the picture, laid out exactly as the instance buffer stores it:
/// either the rounded, see-through plate of a panel of text, or one character on it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct OverlayQuad {
  /// Left, top, width and height, in pixels from the picture's top-left corner. A
  /// character's rectangle is exactly its glyph's cells, five across and nine down.
  pub rect: [f32; 4],
  /// Linear red, green and blue, and how opaque, 0–1: the plate's colour, or the ink of a
  /// character's lit cells (its dark cells show what is behind).
  pub color: [f32; 4],
  /// Side of one cell of the glyph, in whole pixels; 0 for a plate.
  pub cell: f32,
  /// Radius of a plate's rounded corners, in pixels; 0 for a character.
  pub radius: f32,
  /// A character's lit cells as `glyph_bits` gives them, its low 32 bits first; 0 for a
  /// plate.
  pub bits: [u32; 2],
}

impl OverlayQuad {
  /// Where each field goes in the shader. The location numbers must match `QuadInput` in
  /// overlay.wgsl.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
    0 => Float32x4,
    1 => Float32x4,
    2 => Float32,
    3 => Float32,
    4 => Uint32x2,
  ];

  /// Whether this is a character, not a plate.
  #[must_use]
  pub fn is_character(&self) -> bool {
    self.cell > 0.0
  }

  /// A character's lit cells, as `glyph_bits` gives them; 0 for a plate.
  #[must_use]
  pub fn glyph(&self) -> u64 {
    let [low, high] = self.bits;

    u64::from(low) | (u64::from(high) << u32::BITS)
  }
}
