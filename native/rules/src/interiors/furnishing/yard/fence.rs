//! A length of fence running along x. Mirrors `renderer/interiors/yard/fence.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// Half the fence's thickness, in meters. Same value as in fence.js.
const HALF_DEPTH: f64 = 0.15;

/// Length, in meters, where the plan gives none. Same value as the default of `length` in fence.js.
const DEFAULT_LENGTH: f64 = 8.0;

/// A length of fence running along x. `x` and `z` are where it stands, in meters; an argument
/// given as `None` takes the JavaScript default.
pub fn fence(x: f64, z: f64, length: Option<f64>) -> Item {
  let length = length.unwrap_or(DEFAULT_LENGTH);

  Item {
    collider: Some(Collider::new(x, z, length / 2.0, HALF_DEPTH)),
    ..Item::bare(Made::Fence { x, z, length })
  }
}
