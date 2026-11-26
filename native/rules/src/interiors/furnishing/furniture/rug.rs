//! A rug. Mirrors `renderer/interiors/furniture/rug.js`.

use crate::interiors::furnishing::{Item, Made};

/// Colour of the rug, where the plan gives none. Same value as the default of `color` in rug.js.
const DEFAULT_COLOR: &str = "#7a2f33";

/// A rug. It lies flat and blocks no one. `x` and `z` are where it stands, in meters; an argument
/// given as `None` takes the JavaScript default.
pub fn rug(x: f64, z: f64, w: f64, d: f64, color: Option<&'static str>) -> Item {
  let color = color.unwrap_or(DEFAULT_COLOR);

  Item {
    ..Item::bare(Made::Rug { x, z, w, d, color })
  }
}
