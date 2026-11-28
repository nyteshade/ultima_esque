//! One corner of a living thing's mesh.

/// One corner of a living thing, as a renderer copies it into a vertex buffer. Its place
/// is given in the frame of the bone it hangs on, so posing the thing moves no vertex,
/// only the bones.
///
/// A corner may follow a second bone as well, by [`LifeVertex::weight_b`]: near a joint it
/// blends between the bone above the joint and the bone below, so the surface bends
/// smoothly instead of creasing. A corner with no second bone (`weight_b` 0) moves exactly
/// as it always did.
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
  /// Which bone the corner moves with: its place in the model's list of bones. This is the
  /// first of the two bones it may follow, and the one its place is given from.
  pub bone: u8,
  /// The second bone the corner follows, as its place in the model's list. Equal to
  /// [`LifeVertex::bone`] when the corner follows one bone only.
  pub bone_b: u8,
  /// The second bone's share of the corner's place, 0–255 meaning 0–1. The first bone's
  /// share is what is left: 255 less this. 0 means the corner follows one bone only.
  pub weight_b: u8,
  /// Which of the drawn thing's colours dyes it: `Dye::number`.
  pub dye: u8,
  /// Which piece it belongs to: `LifePiece::number`, 0 for what every one has.
  pub piece: u8,
  /// True for a corner that gives its own light (a flame, a lit lantern's glass): drawn
  /// at its colour whatever light falls on it.
  pub glow: bool,
}
