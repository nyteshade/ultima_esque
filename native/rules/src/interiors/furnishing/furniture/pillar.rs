//! A stone pillar. Mirrors `renderer/interiors/furniture/pillar.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// How much wider than the shaft's radius the base is, by half. Same value as in pillar.js.
const FOOTPRINT: f64 = 1.3;

/// Height, in meters, where the plan gives none. Same value as the default of `height` in
/// pillar.js.
const DEFAULT_HEIGHT: f64 = 5.0;

/// Radius of the shaft, in meters, where the plan gives none. Same value as the default of
/// `radius` in pillar.js.
const DEFAULT_RADIUS: f64 = 0.4;

/// A stone pillar. `x` and `z` are where it stands, in meters; an argument given as `None`
/// takes the JavaScript default.
pub fn pillar(x: f64, z: f64, height: Option<f64>, radius: Option<f64>) -> Item {
  let height = height.unwrap_or(DEFAULT_HEIGHT);
  let radius = radius.unwrap_or(DEFAULT_RADIUS);

  Item {
    collider: Some(Collider::new(x, z, radius * FOOTPRINT, radius * FOOTPRINT)),
    ..Item::bare(Made::Pillar {
      x,
      z,
      height,
      radius,
    })
  }
}
