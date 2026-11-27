//! One corner of a living thing's mesh.

/// One corner of a living thing, as a renderer copies it into a vertex buffer. Its place
/// is given in the frame of the bone it hangs on, so posing the thing moves no vertex,
/// only the bones.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LifeVertex {
  /// Where the corner is, in metres from its bone's pivot: x to the thing's +x side, y
  /// up, z the way it faces.
  pub position: [f32; 3],
  /// Unit vector pointing out of the surface, in the same frame.
  pub normal: [f32; 3],
  /// Colour in linear light, 0–1 a channel. For a dyed corner this is its shading, near
  /// white, which the dye's colour is multiplied by.
  pub color: [f32; 3],
  /// How rough the surface is to light, 0–1.
  pub roughness: f32,
  /// Which bone the corner moves with: its place in the model's list of bones.
  pub bone: u8,
  /// Which of the drawn thing's colours dyes it: `Dye::number`.
  pub dye: u8,
  /// Which piece it belongs to: `LifePiece::number`, 0 for what every one has.
  pub piece: u8,
  /// True for a corner that gives its own light (a flame, a lit lantern's glass): drawn
  /// at its colour whatever light falls on it.
  pub glow: bool,
}
