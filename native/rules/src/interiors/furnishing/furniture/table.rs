//! A table: a top on four legs. Mirrors `renderer/interiors/furniture/table.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// Width along x, in meters, where the plan gives none. Same value as the default of `w` in
/// table.js.
const DEFAULT_W: f64 = 2.4;

/// Depth along z, in meters, where the plan gives none. Same value as the default of `d` in
/// table.js.
const DEFAULT_D: f64 = 1.1;

/// A table: a top on four legs. `x` and `z` are where it stands, in meters; an argument given as
/// `None` takes the JavaScript default.
pub fn table(x: f64, z: f64, w: Option<f64>, d: Option<f64>) -> Item {
  let w = w.unwrap_or(DEFAULT_W);
  let d = d.unwrap_or(DEFAULT_D);

  Item {
    collider: Some(Collider::new(x, z, w / 2.0, d / 2.0)),
    ..Item::bare(Made::Table { x, z, w, d })
  }
}
