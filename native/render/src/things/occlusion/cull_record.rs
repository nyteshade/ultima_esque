//! One copy the picture may draw, as the culling shader is told it.

/// One copy of a model chosen for the picture, laid out as the culling shader reads it
/// (`Record` in cull.wgsl): the ball that holds it and where it goes if it is seen.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct CullRecord {
  /// The middle of the ball that holds the copy, relative to the camera's place on the
  /// map, in meters: east, above sea level, south; then its radius, in meters.
  pub(crate) ball: [f32; 4],
  /// Where the copy's draw begins in the instance buffers: the kept copies of the draw are
  /// written from there on.
  pub(crate) first: u32,
  /// Which of the frame's culled draws the copy belongs to: its place among them.
  pub(crate) draw: u32,
  /// Where the copy itself is in the instance buffer of chosen copies.
  pub(crate) source: u32,
  /// Unused; keeps the record a whole number of 16-byte rows.
  pub(crate) unused: u32,
}
