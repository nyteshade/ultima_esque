//! A boulder. Mirrors `renderer/interiors/furniture/boulder.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// The share of the boulder's radius that blocks the way. Same value as in boulder.js.
const FOOTPRINT: f64 = 0.85;

/// Radius, in meters, where the plan gives none. Same value as the default of `radius` in
/// boulder.js.
const DEFAULT_RADIUS: f64 = 1.2;

/// A boulder. `x` and `z` are where it stands, in meters; an argument given as `None`
/// takes the JavaScript default.
pub fn boulder(x: f64, z: f64, radius: Option<f64>) -> Item {
  let radius = radius.unwrap_or(DEFAULT_RADIUS);

  Item {
    collider: Some(Collider::new(x, z, radius * FOOTPRINT, radius * FOOTPRINT)),
    ..Item::bare(Made::Boulder { x, z, radius })
  }
}
