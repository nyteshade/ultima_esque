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

/// Side of a cottage's chimney stack, in metres: two and a half bricks, a single flue
/// with a half-brick wall round it.
pub const CHIMNEY_SIDE: f64 = 0.6;

/// How far a chimney's top stands above the ridge, in metres: two feet, the old rule
/// for a flue that draws without blowing back.
pub const CHIMNEY_ABOVE_RIDGE: f64 = 0.6;
