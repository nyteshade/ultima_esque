//! A point inside a place.

/// A point inside a place, in meters from its middle, `y` up from the floor: where a
/// lamp hangs, where smoke leaves a chimney.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
  /// Along x, in meters.
  pub x: f64,
  /// Up from the floor, in meters.
  pub y: f64,
  /// Along z, in meters.
  pub z: f64,
}

impl Point {
  /// The point `(x, y, z)`, in meters.
  pub fn new(x: f64, y: f64, z: f64) -> Self {
    Self { x, y, z }
  }
}
