//! A crate. Mirrors `renderer/interiors/furniture/crate.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// Length of each side, in meters, where the plan gives none. Same value as the default of `size`
/// in crate.js.
const DEFAULT_SIZE: f64 = 0.8;

/// A crate. `x` and `z` are where it stands, in meters; an argument given as `None`
/// takes the JavaScript default.
pub fn crate_of(x: f64, z: f64, size: Option<f64>) -> Item {
  let size = size.unwrap_or(DEFAULT_SIZE);

  Item {
    collider: Some(Collider::new(x, z, size / 2.0, size / 2.0)),
    ..Item::bare(Made::Crate { x, z, size })
  }
}
