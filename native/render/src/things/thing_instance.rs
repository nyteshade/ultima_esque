//! One copy of a model, as the GPU stores it.

/// One drawn copy of a model at one level of detail, laid out exactly as the instance
/// buffer stores it: four `vec4`s. Must match the instance fields of `VertexInput` in
/// things.wgsl and things_shadow.wgsl.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ThingInstance {
  /// Where the model's origin is, relative to the camera's place on the map, in meters:
  /// east, above sea level, south.
  pub place: [f32; 3],
  /// Its size, as a multiple of the model's.
  pub scale: f32,
  /// How it is turned: the x, y and z of a unit quaternion whose w is not negative, so
  /// that w is the square root of what they leave of 1.
  pub turn: [f32; 3],
  /// How much of it shows while it changes level of detail: 1 for all of it; a share
  /// between 0 and 1 for the level fading in; and minus the share that still shows for
  /// the level fading out, which shows exactly the pixels the other does not.
  pub fade: f32,
  /// What the colour of everything but its leaves is multiplied by.
  pub tint: [f32; 3],
  /// Where it is in the wind's sway, in radians: so two trees side by side do not move
  /// as one.
  pub phase: f32,
  /// What the colour of its leaves is multiplied by.
  pub leaf_tint: [f32; 3],
  /// How wide the whole thing is at this scale, in meters: what it fades out by when it
  /// is only a few pixels across.
  pub size: f32,
}

impl ThingInstance {
  /// Where each field goes in the shader, after the vertex's own locations.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4];
}
