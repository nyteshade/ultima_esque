//! A sheet that pieces are laid on: a wall's face, a floor, a roof's slope.

use crate::math::Vec3;

/// A sheet in a building that pieces are laid on, flat or bent. A place on it is given
/// as metres along it, metres up it and metres out of it (proud of the sheet when
/// positive, let into it when negative).
pub(in super::super) struct Face<'a> {
  /// Carries (along, up, out) to where that place is in the building.
  map: Box<dyn Fn(f64, f64, f64) -> Vec3 + 'a>,
}

impl<'a> Face<'a> {
  /// A flat sheet through `origin`, with `along`, `up` and `out` each one metre long.
  pub(in super::super) fn flat(origin: Vec3, along: Vec3, up: Vec3, out: Vec3) -> Self {
    Self {
      map: Box::new(move |a, u, o| origin + along * a + up * u + out * o),
    }
  }

  /// A sheet bent any way: `map` carries (along, up, out) to its place.
  pub(in super::super) fn bent(map: impl Fn(f64, f64, f64) -> Vec3 + 'a) -> Self {
    Self { map: Box::new(map) }
  }

  /// Where the place `along`, `up` and `out` is in the building.
  pub(in super::super) fn at(&self, along: f64, up: f64, out: f64) -> Vec3 {
    (self.map)(along, up, out)
  }
}
