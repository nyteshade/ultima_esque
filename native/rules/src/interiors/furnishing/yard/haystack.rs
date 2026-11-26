//! A haystack. Mirrors `renderer/interiors/yard/haystack.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// The stack's radius, in meters. Same value as in haystack.js.
const RADIUS: f64 = 1.1;

/// A haystack. `x` and `z` are where it stands, in meters; an argument given as `None`
/// takes the JavaScript default.
pub fn haystack(x: f64, z: f64) -> Item {
  Item {
    collider: Some(Collider::new(x, z, RADIUS, RADIUS)),
    ..Item::bare(Made::Haystack { x, z })
  }
}
