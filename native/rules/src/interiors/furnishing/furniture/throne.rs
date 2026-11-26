//! A high-backed throne on a step. Mirrors `renderer/interiors/furniture/throne.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// Half the step's width, in meters. Same value as in throne.js.
const HALF_WIDTH: f64 = 1.1;

/// Half the step's depth, in meters. Same value as in throne.js.
const HALF_DEPTH: f64 = 0.9;

/// Colour of the cloth on its back, where the plan gives none. Same value as the default of
/// `color` in throne.js.
const DEFAULT_COLOR: &str = "#6a2f3f";

/// A high-backed throne on a step. `x` and `z` are where it stands, in meters; an argument given
/// as `None` takes the JavaScript default.
pub fn throne(x: f64, z: f64, color: Option<&'static str>) -> Item {
  let color = color.unwrap_or(DEFAULT_COLOR);

  Item {
    collider: Some(Collider::new(x, z, HALF_WIDTH, HALF_DEPTH)),
    ..Item::bare(Made::Throne { x, z, color })
  }
}
