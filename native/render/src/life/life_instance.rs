//! One living thing as the instance buffer stores it.

/// One drawn living thing, as `LifeInstance` in life.wgsl reads it: where its bones begin
/// in the frame's list of bone matrices, which pieces it has, and its six dyes.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct LifeInstance {
  /// Where its first bone's matrix is in the frame's list.
  pub(super) first_bone: u32,
  /// Its pieces, as `LifePiece::mask`.
  pub(super) pieces: u32,
  /// Unused: keeps the dyes on a 16-byte boundary, as WGSL lays a `vec4` out.
  pub(super) spare: [u32; 2],
  /// Each dye: linear red, green, blue and glow, in the order of `Dye::SLOTS`.
  pub(super) dyes: [[f32; 4]; 6],
}
