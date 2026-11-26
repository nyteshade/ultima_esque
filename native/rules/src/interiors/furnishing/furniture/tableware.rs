//! A place laid at a table: a tankard, and sometimes a wooden plate with bread on it. Mirrors
//! `renderer/interiors/furniture/tableware.js`.

use crate::interiors::furnishing::{Item, Made};

/// True to set a plate beside the tankard, where the plan gives none. Same value as the default of
/// `meal` in tableware.js.
const DEFAULT_MEAL: bool = false;

/// Height of the surface it stands on, in meters; a table top is 0.9, where the plan gives none.
/// Same value as the default of `y` in tableware.js.
const DEFAULT_Y: f64 = 0.9;

/// A place laid at a table: a tankard, and sometimes a wooden plate with bread on it. It blocks no
/// one. `x` and `z` are where it stands, in meters; an argument given as `None` takes the
/// JavaScript default.
pub fn tableware(x: f64, z: f64, meal: Option<bool>, y: Option<f64>) -> Item {
  let meal = meal.unwrap_or(DEFAULT_MEAL);
  let y = y.unwrap_or(DEFAULT_Y);

  Item {
    ..Item::bare(Made::Tableware { x, z, meal, y })
  }
}
