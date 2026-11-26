//! A banner hanging high on a wall. Mirrors `renderer/interiors/furniture/banner.js`.

use crate::interiors::furnishing::{Item, Made};

/// Colour of the cloth, where the plan gives none. Same value as the default of `color` in
/// banner.js.
const DEFAULT_COLOR: &str = "#6a2f3f";

/// A banner hanging high on a wall. It blocks no one. `x` and `z` are where it stands, in meters;
/// an argument given as `None` takes the JavaScript default.
pub fn banner(x: f64, z: f64, color: Option<&'static str>) -> Item {
  let color = color.unwrap_or(DEFAULT_COLOR);

  Item {
    ..Item::bare(Made::Banner { x, z, color })
  }
}
