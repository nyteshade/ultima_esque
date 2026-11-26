//! Ground that something covers.

/// Ground an item covers, where nothing grows: a middle and half sizes, in meters.
/// Mirrors the `paved` of an `Item` in `renderer/interiors/furniture/common.js`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Patch {
  /// Middle, along x, in meters.
  pub x: f64,
  /// Middle, along z, in meters.
  pub z: f64,
  /// Half its width along x, in meters.
  pub hw: f64,
  /// Half its depth along z, in meters.
  pub hd: f64,
}

impl Patch {
  /// The ground about `(x, z)` with half sizes `hw` and `hd`, in meters.
  pub fn new(x: f64, z: f64, hw: f64, hd: f64) -> Self {
    Self { x, z, hw, hd }
  }

  /// Whether a point is within `margin` meters of the ground covered, along both axes.
  pub fn reaches(&self, x: f64, z: f64, margin: f64) -> bool {
    (x - self.x).abs() < self.hw + margin && (z - self.z).abs() < self.hd + margin
  }
}
