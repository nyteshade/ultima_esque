//! A cat asleep on the floor, small enough to step over. Mirrors
//! `renderer/interiors/furniture/cat.js`.

use crate::interiors::furnishing::{Item, Made};

/// Colour of its coat, where the plan gives none. Same value as the default of `fur` in cat.js.
const DEFAULT_FUR: &str = "#3a3430";

/// A cat asleep on the floor, small enough to step over. `x` and `z` are where it stands, in
/// meters; an argument given as `None` takes the JavaScript default.
pub fn cat(x: f64, z: f64, fur: Option<&'static str>) -> Item {
  let fur = fur.unwrap_or(DEFAULT_FUR);

  Item {
    ..Item::bare(Made::Cat { x, z, fur })
  }
}
