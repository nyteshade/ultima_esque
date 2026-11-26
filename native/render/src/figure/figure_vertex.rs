//! One corner of a figure's mesh.

/// One vertex of a figure, laid out exactly as the vertex buffer stores it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct FigureVertex {
  /// Where the vertex is, in meters from the joint it moves with: x to the figure's +x
  /// side, y up, z the way the figure faces.
  pub position: [f32; 3],
  /// Unit vector pointing out of the surface, in the same frame.
  pub normal: [f32; 3],
  /// The part's colour, linear red, green and blue, each 0–1.
  pub color: [f32; 3],
  /// Which joint the vertex moves with: a position in `rules::character::JOINTS`.
  pub joint: u32,
  /// How rough the part is to light, 0–1: its material's roughness.
  pub roughness: f32,
}

impl FigureVertex {
  /// Where each field goes in the shader. The location numbers must match `VertexInput` in
  /// figure.wgsl.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Uint32, 4 => Float32
  ];
}
