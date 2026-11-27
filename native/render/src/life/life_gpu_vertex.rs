//! One corner of a living thing as the vertex buffer stores it.

use models::LifeVertex;

/// How many bits of [`LifeGpuVertex::tags`] each of its four bytes takes, and so how far
/// each is shifted: the bone in the lowest byte, then the dye, the piece and the glow.
/// life.wgsl and life_shadow.wgsl take the same figures from here.
pub(crate) const TAG_BITS: u32 = 8;

/// One vertex of a living thing, laid out exactly as the vertex buffer stores it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct LifeGpuVertex {
  /// Where the corner is, in metres from its bone's pivot.
  pub position: [f32; 3],
  /// Unit vector pointing out of the surface, in the same frame.
  pub normal: [f32; 3],
  /// Linear colour, or a dyed corner's shading.
  pub color: [f32; 3],
  /// How rough the surface is to light, 0–1.
  pub roughness: f32,
  /// The bone, the dye, the piece and whether it glows, a byte each from the lowest
  /// (see [`TAG_BITS`]).
  pub tags: u32,
}

impl LifeGpuVertex {
  /// Where each field goes in the shaders. The location numbers must match `VertexInput`
  /// in life.wgsl.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32, 4 => Uint32
  ];

  /// The vertex of a living thing's corner.
  #[must_use]
  pub fn of(vertex: &LifeVertex) -> Self {
    Self {
      position: vertex.position,
      normal: vertex.normal,
      color: vertex.color,
      roughness: vertex.roughness,
      tags: u32::from(vertex.bone)
        | u32::from(vertex.dye) << TAG_BITS
        | u32::from(vertex.piece) << (TAG_BITS * 2)
        | u32::from(vertex.glow) << (TAG_BITS * 3),
    }
  }
}
