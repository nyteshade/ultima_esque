//! A set of shelves against a wall. Mirrors `renderer/interiors/furniture/shelves.js`.

use crate::interiors::furnishing::{Collider, Item, Made};
use world::js_number::{cos, sin};

/// Half the shelves' depth, in meters: how far out from the wall their middle is. Same
/// value as the `0.17` in shelves.js.
const HALF_DEPTH: f64 = 0.17;

/// Half the shelves' width along the wall, in meters. Same value as in shelves.js.
const HALF_WIDTH: f64 = 0.75;

/// A wall whose facing has a cosine larger than this, either way, runs along x. Same
/// value as in shelves.js.
const ALONG_X_ABOVE: f64 = 0.5;

/// A set of shelves against a wall, with jars, bowls and books on them. `x` and `z` are
/// where its back meets the wall, in meters, and `turn` which way the wall faces, in
/// radians.
pub fn shelves(x: f64, z: f64, turn: f64) -> Item {
  let deep = cos(turn).abs() > ALONG_X_ABOVE;
  let collider = Collider::new(
    x + sin(turn) * HALF_DEPTH,
    z + cos(turn) * HALF_DEPTH,
    if deep { HALF_WIDTH } else { HALF_DEPTH },
    if deep { HALF_DEPTH } else { HALF_WIDTH },
  );

  Item {
    collider: Some(collider),
    ..Item::bare(Made::Shelves { x, z, turn })
  }
}
