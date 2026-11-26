//! A three-legged stool. Mirrors `renderer/interiors/furniture/stool.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// Half the width of floor it takes, in meters. Same value as in stool.js.
const RADIUS: f64 = 0.18;

/// A three-legged stool. `x` and `z` are where it stands, in meters; an argument given as `None`
/// takes the JavaScript default.
pub fn stool(x: f64, z: f64) -> Item {
  Item {
    collider: Some(Collider::new(x, z, RADIUS, RADIUS)),
    ..Item::bare(Made::Stool { x, z })
  }
}
