//! A well. Mirrors `renderer/interiors/yard/well.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// Half the width of ground it takes, in meters. Same value as in well.js.
const RADIUS: f64 = 1.2;

/// A well. `x` and `z` are where it stands, in meters; an argument given as `None`
/// takes the JavaScript default.
pub fn well(x: f64, z: f64) -> Item {
  Item {
    collider: Some(Collider::new(x, z, RADIUS, RADIUS)),
    ..Item::bare(Made::Well { x, z })
  }
}
