//! A serving counter: a long panelled front under a broad top. Mirrors
//! `renderer/interiors/furniture/counter.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// How far the top overhangs each end, in meters. Same value as in counter.js.
const OVERHANG: f64 = 0.1;

/// Half the top's depth, in meters. Same value as in counter.js.
const HALF_DEPTH: f64 = 0.48;

/// Length along x, in meters, where the plan gives none. Same value as the default of `w` in
/// counter.js.
const DEFAULT_W: f64 = 5.0;

/// A serving counter: a long panelled front under a broad top. `x` and `z` are where it stands, in
/// meters; an argument given as `None` takes the JavaScript default.
pub fn counter(x: f64, z: f64, w: Option<f64>) -> Item {
  let w = w.unwrap_or(DEFAULT_W);

  Item {
    collider: Some(Collider::new(x, z, w / 2.0 + OVERHANG, HALF_DEPTH)),
    ..Item::bare(Made::Counter { x, z, w })
  }
}
