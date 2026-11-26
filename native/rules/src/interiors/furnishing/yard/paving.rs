//! A stretch of paving stones. Mirrors `renderer/interiors/yard/paving.js`.

use crate::interiors::furnishing::{Item, Made, Patch};

/// Colour of the stones, where the plan gives none. Same value as the default of `color` in
/// paving.js.
const DEFAULT_COLOR: &str = "#b3a98f";

/// A stretch of paving stones. Nothing grows on it. `x` and `z` are where it stands, in meters; an
/// argument given as `None` takes the JavaScript default.
pub fn paving(x: f64, z: f64, w: f64, d: f64, color: Option<&'static str>) -> Item {
  let color = color.unwrap_or(DEFAULT_COLOR);

  Item {
    paved: Some(Patch::new(x, z, w / 2.0, d / 2.0)),
    ..Item::bare(Made::Paving { x, z, w, d, color })
  }
}
