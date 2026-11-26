//! A rack of spears standing against the north wall, with shields leaning at its foot. Mirrors
//! `renderer/interiors/furniture/rack.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// How far out from the wall the middle of what blocks the way is, in meters. Same value as in
/// rack.js.
const FORWARD: f64 = 0.3;

/// Half the rack's width, in meters. Same value as in rack.js.
const HALF_WIDTH: f64 = 0.9;

/// Half the depth of floor it takes, in meters. Same value as in rack.js.
const HALF_DEPTH: f64 = 0.35;

/// A rack of spears standing against the north wall, with shields leaning at its foot. `z` is the
/// wall face. `x` and `z` are where it stands, in meters; an argument given as `None` takes the
/// JavaScript default.
pub fn rack(x: f64, z: f64) -> Item {
  Item {
    collider: Some(Collider::new(x, z + FORWARD, HALF_WIDTH, HALF_DEPTH)),
    ..Item::bare(Made::Rack { x, z })
  }
}
