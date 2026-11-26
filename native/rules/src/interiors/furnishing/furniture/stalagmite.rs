//! A stalagmite. Mirrors `renderer/interiors/furniture/stalagmite.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// The share of its height that is half its width at the floor. Same value as in stalagmite.js.
const FOOTPRINT: f64 = 0.2;

/// Height, in meters, where the plan gives none. Same value as the default of `height` in
/// stalagmite.js.
const DEFAULT_HEIGHT: f64 = 1.8;

/// A stalagmite. `x` and `z` are where it stands, in meters; an argument given as `None`
/// takes the JavaScript default.
pub fn stalagmite(x: f64, z: f64, height: Option<f64>) -> Item {
  let height = height.unwrap_or(DEFAULT_HEIGHT);

  Item {
    collider: Some(Collider::new(x, z, height * FOOTPRINT, height * FOOTPRINT)),
    ..Item::bare(Made::Stalagmite { x, z, height })
  }
}
