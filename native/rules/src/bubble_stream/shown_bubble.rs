//! One bubble as it shows now.

/// One bubble as it shows after a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShownBubble {
  /// Where the bubble is, in meters east.
  pub x: f64,
  /// Its height, in meters.
  pub y: f64,
  /// Where it is, in meters south.
  pub z: f64,
  /// Its radius, in meters: 0 for one that is not in the water.
  pub radius: f64,
}
