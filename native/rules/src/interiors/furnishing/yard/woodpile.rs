//! A stack of split logs. Mirrors `renderer/interiors/yard/woodpile.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// Half the pile's width, in meters. Same value as in woodpile.js.
const HALF_WIDTH: f64 = 0.95;

/// Half the pile's depth, in meters. Same value as in woodpile.js.
const HALF_DEPTH: f64 = 0.5;

/// A stack of split logs. `x` and `z` are where it stands, in meters; an argument given as `None`
/// takes the JavaScript default.
pub fn woodpile(x: f64, z: f64) -> Item {
  Item {
    collider: Some(Collider::new(x, z, HALF_WIDTH, HALF_DEPTH)),
    ..Item::bare(Made::Woodpile { x, z })
  }
}
