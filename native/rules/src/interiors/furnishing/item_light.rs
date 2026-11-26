//! A light something gives off.

/// A point light an item gives off. Mirrors the `light` of an `Item` in
/// `renderer/interiors/furniture/common.js`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemLight {
  /// Along x, in meters.
  pub x: f64,
  /// Up from the floor, in meters.
  pub y: f64,
  /// Along z, in meters.
  pub z: f64,
  /// Its colour, as `#rrggbb`.
  pub color: &'static str,
  /// How bright it is, in the units three.js gives a point light's intensity.
  pub power: f64,
}

impl ItemLight {
  /// A light of a colour and brightness at `(x, y, z)`, in meters.
  pub fn new(x: f64, y: f64, z: f64, color: &'static str, power: f64) -> Self {
    Self {
      x,
      y,
      z,
      color,
      power,
    }
  }
}
