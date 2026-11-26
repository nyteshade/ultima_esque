//! The angle of every joint for one frame.

/// How the figure holds itself for one frame: what `animate` in character.js writes into
/// the figure's groups. Angles are in radians. Each pair is the limb on the figure's -x
/// side, then the one on its +x side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FigurePose {
  /// How far the body leans forward, about its x axis.
  pub body_lean: f64,
  /// How far the body sways to one side, about its z axis.
  pub body_sway: f64,
  /// How far the body is lifted, in meters: the bob of a stride, or the drop into a seat.
  pub body_lift: f64,
  /// Each leg: the swing of the thigh at the hip, then the bend of the knee, both about x.
  pub legs: [[f64; 2]; 2],
  /// Each arm: the swing of the upper arm at the shoulder about x, how far it is held out
  /// from the body about z, then the bend of the elbow about x.
  pub arms: [[f64; 3]; 2],
  /// How far the cloak streams out behind, about its x axis.
  pub cloak: f64,
}
