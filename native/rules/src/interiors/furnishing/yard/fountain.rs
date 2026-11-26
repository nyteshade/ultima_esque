//! A fountain in a round basin. Mirrors `renderer/interiors/yard/fountain.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// The basin's radius, in meters. Same value as in fountain.js.
const RADIUS: f64 = 2.7;

/// A fountain in a round basin. `x` and `z` are where it stands, in meters; an argument given as
/// `None` takes the JavaScript default.
pub fn fountain(x: f64, z: f64) -> Item {
  Item {
    collider: Some(Collider::new(x, z, RADIUS, RADIUS)),
    ..Item::bare(Made::Fountain { x, z })
  }
}
