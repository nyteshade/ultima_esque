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
  /// The second joint the vertex follows, as a position in `rules::character::JOINTS`:
  /// the same as [`FigureVertex::joint`] for a corner that follows one joint only.
  pub joint_b: u32,
  /// The second joint's share of the vertex's place, 0–1. The first joint's share is what
  /// is left. A corner near a joint follows the joint above it and the one below at once,
  /// so the surface bends over the joint instead of creasing at it.
  pub share_b: f32,
  /// Where the vertex is, in meters from the SECOND joint's pivot: the same place in the
  /// figure, given from the other joint. A joint's matrix takes a point given from its own
  /// pivot, so a corner that follows two joints needs its place from each of them; the two
  /// differ by the distance between the pivots.
  pub position_b: [f32; 3],
}

impl FigureVertex {
  /// Where each field goes in the shader. The location numbers must match `VertexInput` in
  /// figure.wgsl.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 8] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Uint32, 4 => Float32,
    5 => Uint32, 6 => Float32, 7 => Float32x3
  ];
}
