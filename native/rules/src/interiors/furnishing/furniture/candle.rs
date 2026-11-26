//! A lit candle on a holder. Mirrors `renderer/interiors/furniture/candle.js`.

use crate::interiors::furnishing::{Item, ItemLight, Made};

/// How far above what it stands on the flame is, in meters. Same value as in candle.js.
const FLAME_ABOVE: f64 = 0.27;

/// Colour of its light. Same value as in candle.js.
const LIGHT_COLOR: &str = "#ffc27a";

/// How bright it is. Same value as in candle.js.
const LIGHT_POWER: f64 = 1.6;

/// Height of the surface it stands on, in meters; a table top is 0.9, where the plan gives none.
/// Same value as the default of `y` in candle.js.
const DEFAULT_Y: f64 = 0.9;

/// A lit candle on a holder. It stands on whatever is at the height given, and blocks no one. `x`
/// and `z` are where it stands, in meters; an argument given as `None` takes the JavaScript
/// default.
pub fn candle(x: f64, z: f64, y: Option<f64>) -> Item {
  let y = y.unwrap_or(DEFAULT_Y);

  Item {
    light: Some(ItemLight::new(
      x,
      y + FLAME_ABOVE,
      z,
      LIGHT_COLOR,
      LIGHT_POWER,
    )),
    ..Item::bare(Made::Candle { x, z, y })
  }
}
