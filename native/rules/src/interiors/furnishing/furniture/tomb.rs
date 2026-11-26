//! A stone tomb with a heavy lid. Mirrors `renderer/interiors/furniture/tomb.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// Half the lid's width, in meters. Same value as in tomb.js.
const HALF_WIDTH: f64 = 0.62;

/// Half the lid's length, in meters. Same value as in tomb.js.
const HALF_LENGTH: f64 = 1.22;

/// A stone tomb with a heavy lid. `x` and `z` are where it stands, in meters; an argument given as
/// `None` takes the JavaScript default.
pub fn tomb(x: f64, z: f64) -> Item {
  Item {
    collider: Some(Collider::new(x, z, HALF_WIDTH, HALF_LENGTH)),
    ..Item::bare(Made::Tomb { x, z })
  }
}
