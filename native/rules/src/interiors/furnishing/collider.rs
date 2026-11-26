//! Floor that something takes up.

/// Floor area the avatar can't walk through: a middle and half sizes, in meters. Mirrors
/// the `collider` of an `Item` in `renderer/interiors/furniture/common.js`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Collider {
  /// Middle, along x, in meters.
  pub x: f64,
  /// Middle, along z, in meters.
  pub z: f64,
  /// Half its width along x, in meters. A person who is away has a negative one, which
  /// nothing can touch.
  pub hw: f64,
  /// Half its depth along z, in meters.
  pub hd: f64,
  /// Its height, in meters, given for things tall enough to block the camera.
  pub h: Option<f64>,
}

impl Collider {
  /// A thing of no particular height at `(x, z)` with half sizes `hw` and `hd`, in meters.
  pub fn new(x: f64, z: f64, hw: f64, hd: f64) -> Self {
    Self {
      x,
      z,
      hw,
      hd,
      h: None,
    }
  }

  /// Whether a point is within `margin` meters of the area, along both axes.
  pub fn reaches(&self, x: f64, z: f64, margin: f64) -> bool {
    (x - self.x).abs() < self.hw + margin && (z - self.z).abs() < self.hd + margin
  }
}
