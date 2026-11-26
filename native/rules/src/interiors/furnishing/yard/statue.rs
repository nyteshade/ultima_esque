//! A statue on a plinth. Mirrors `renderer/interiors/yard/statue.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// Half the plinth's width, in meters. Same value as in statue.js.
const HALF_WIDTH: f64 = 0.8;

/// Height of the statue, in meters: tall enough that the camera rises over it. Same
/// value as in statue.js.
const HEIGHT: f64 = 4.0;

/// A statue on a plinth at `(x, z)`, in meters.
pub fn statue(x: f64, z: f64) -> Item {
  Item {
    collider: Some(Collider {
      h: Some(HEIGHT),
      ..Collider::new(x, z, HALF_WIDTH, HALF_WIDTH)
    }),
    ..Item::bare(Made::Statue { x, z })
  }
}
