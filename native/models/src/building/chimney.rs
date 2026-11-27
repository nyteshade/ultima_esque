//! A chimney stack.

/// A chimney: a stack that rises from the hearth through the roof.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chimney {
  /// The middle of the stack: x in the building, in metres.
  pub x: f64,
  /// The middle of the stack: z in the building.
  pub z: f64,
  /// Side of the square stack, in metres.
  pub side: f64,
  /// Height of the top of the stack above the ground, in metres; its capping course and
  /// its pot stand above that.
  pub top: f64,
}

/// Side of a house's chimney stack, in metres: a 9-inch (0.23 m) square flue inside
/// walls of 13-inch (0.335 m) rubble stone each side, the least a stone stack is built
/// with. It is also the depth of the hearth it stands over, so the stack's back is the
/// hearth's back.
pub const CHIMNEY_SIDE: f64 = 0.9;

/// Side of the flue inside a stack, in metres: 9 inches, the old size for one fire.
pub const FLUE_SIDE: f64 = 0.23;

/// How far a chimney's top stands above the ridge, in metres: three feet. A flue draws
/// without blowing back only when its top is clear of the eddy the wind makes over the
/// ridge; the old builders' rule (and the rule American codes still give) is three feet
/// above the roof where the stack leaves it, and a stack at the ridge is measured from
/// the ridge. (English regulations ask 0.6 m at a tiled ridge and 1.8 m over thatch;
/// three feet lies between.)
pub const CHIMNEY_ABOVE_RIDGE: f64 = 0.9;

/// How far the front of a stack built against a wall stands into the room from the
/// wall's inside face, in metres: the depth of a hearth's breast (`BREAST_DEPTH` in
/// `furniture/home/hearth.rs`), which the stack carries on upward. The rest of the
/// stack's [`CHIMNEY_SIDE`] is in the wall's thickness, as a gable chimney's is, so a
/// stack against a wall has its middle `CHIMNEY_IN_ROOM - CHIMNEY_SIDE / 2` from the
/// inside face.
pub const CHIMNEY_IN_ROOM: f64 = 0.5;
