//! One corner of a living thing as the vertex buffer stores it.

use models::{LifeVertex, Vec3};

use crate::narrow::narrow;

/// How many bits of [`LifeGpuVertex::tags`] and [`LifeGpuVertex::blend`] each of their
/// bytes takes, and so how far each is shifted. In `tags`: the bone, then the dye, the
/// piece and the glow. In `blend`: the second bone, then its share of the corner's place.
/// life.wgsl and life_shadow.wgsl take the same figures from here.
pub(crate) const TAG_BITS: u32 = 8;

/// What a corner's second bone's share is out of, as a whole number: 255 is all of it, so
/// a share of 255 is 1. life.wgsl and life_shadow.wgsl take the same figure from here.
pub(crate) const WEIGHT_ONE: f32 = 255.0;

/// One vertex of a living thing, laid out exactly as the vertex buffer stores it.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct LifeGpuVertex {
  /// Where the corner is, in metres in the thing's own space as it stands at rest.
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
  /// The second bone the corner follows and its share of the corner's place, a byte each
  /// from the lowest (see [`TAG_BITS`] and [`WEIGHT_ONE`]).
  pub blend: u32,
}

impl LifeGpuVertex {
  /// Where each field goes in the shaders. The location numbers must match `VertexInput`
  /// in life.wgsl.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32, 4 => Uint32, 5 => Uint32
  ];

  /// The vertex of a living thing's corner, its place moved from its bone's pivot into the
  /// thing's own space at rest by adding `rest`, the offset of the bone it hangs on.
  #[must_use]
  pub fn of(vertex: &LifeVertex, rest: Vec3) -> Self {
    let [x, y, z] = vertex.position.map(f64::from);

    Self {
      position: [narrow(x + rest.x), narrow(y + rest.y), narrow(z + rest.z)],
      normal: vertex.normal,
      color: vertex.color,
      roughness: vertex.roughness,
      tags: u32::from(vertex.bone)
        | u32::from(vertex.dye) << TAG_BITS
        | u32::from(vertex.piece) << (TAG_BITS * 2)
        | u32::from(vertex.glow) << (TAG_BITS * 3),
      blend: u32::from(vertex.bone_b) | u32::from(vertex.weight_b) << TAG_BITS,
    }
  }
}
