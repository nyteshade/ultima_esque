//! One corner of the ground mesh.

/// One vertex of a terrain chunk, laid out exactly as the vertex buffer stores it. The
/// fields are the `position`, `normal`, `color` and `surface` attributes of
/// chunk-geometry.js. Its `uv` attribute is not kept: it is the vertex's place on the map
/// over the size of the grain, which the shader works out from the place itself.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct TerrainVertex {
  /// Where the vertex is, in meters from the chunk's north-west corner at sea level: x east,
  /// y up, z south.
  pub position: [f32; 3],
  /// Unit vector pointing out of the ground.
  pub normal: [f32; 3],
  /// Ground colour, linear red, green and blue, each 0–1.
  pub color: [f32; 3],
  /// How much of the ground here is rock, sand and soil, each 0–1, the rest being grass,
  /// and then how strongly it glows with heat, 0–1: `rules::GroundCover::surface`. Each
  /// share is drawn with its own grain, and foam does not gather on soil.
  pub surface: [f32; 4],
}

impl TerrainVertex {
  /// Where each field goes in the shader. The location numbers must match `VertexInput` in
  /// terrain.wgsl; location 4 there is the per-chunk offset.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x4];
}
