//! Points on a model that something else hangs off: a light, a plume of smoke, a way in.

use crate::math::Vec3;

/// What stands at a marked point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MarkerKind {
  /// A flame or lamp that lights its surroundings. Where a flame shows, the marked
  /// point is the foot of the flame.
  Light {
    /// Colour of the light as three sRGB bytes.
    color: [u8; 3],
    /// How strong it is, in the browser version's point-light units (a hearth is 13, a
    /// candle 1.6).
    power: f64,
    /// Width and height of the flame that shows, in metres, standing on the marked
    /// point: the renderer draws the flame there. Zeros where no flame shows (a glow, a
    /// lamp behind glass).
    flame: [f64; 2],
  },
  /// Where smoke rises from: a chimney top.
  Smoke,
  /// The middle of a doorway's threshold, for whoever walks through or is sent inside.
  Entrance,
  /// Where someone lies to sleep.
  Bed,
  /// Where someone stands to work: behind a counter or a stall.
  Post,
}

/// One marked point of a model, in the model's own space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Marker {
  /// What stands here.
  pub kind: MarkerKind,
  /// Where, in metres.
  pub at: Vec3,
  /// Which way it faces, as a turn about the vertical in radians (0 faces south, +z).
  pub facing: f64,
}
