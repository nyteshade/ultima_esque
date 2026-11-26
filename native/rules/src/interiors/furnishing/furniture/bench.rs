//! A bench. Mirrors `renderer/interiors/furniture/bench.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// Half the bench's depth, in meters. Same value as in bench.js.
const HALF_DEPTH: f64 = 0.2;

/// Length along x, in meters, where the plan gives none. Same value as the default of `w` in
/// bench.js.
const DEFAULT_W: f64 = 2.2;

/// A bench. `x` and `z` are where it stands, in meters; an argument given as `None`
/// takes the JavaScript default.
pub fn bench(x: f64, z: f64, w: Option<f64>) -> Item {
  let w = w.unwrap_or(DEFAULT_W);

  Item {
    collider: Some(Collider::new(x, z, w / 2.0, HALF_DEPTH)),
    ..Item::bare(Made::Bench { x, z, w })
  }
}
