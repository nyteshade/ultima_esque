//! A cluster of softly glowing mushrooms. Mirrors `renderer/interiors/furniture/mushrooms.js`.

use crate::interiors::furnishing::{Item, ItemLight, Made};

/// Height of the glow, in meters. Same value as in mushrooms.js.
const LIGHT_HEIGHT: f64 = 0.9;

/// How bright the glow is. Same value as in mushrooms.js.
const LIGHT_POWER: f64 = 3.5;

/// Colour of the caps and of their light, where the plan gives none. Same value as the default of
/// `glow` in mushrooms.js.
const DEFAULT_GLOW: &str = "#8dffd0";

/// A cluster of softly glowing mushrooms. It blocks no one. `x` and `z` are where it stands, in
/// meters; an argument given as `None` takes the JavaScript default.
pub fn mushrooms(x: f64, z: f64, glow: Option<&'static str>) -> Item {
  let glow = glow.unwrap_or(DEFAULT_GLOW);

  Item {
    light: Some(ItemLight::new(x, LIGHT_HEIGHT, z, glow, LIGHT_POWER)),
    ..Item::bare(Made::Mushrooms { x, z, glow })
  }
}
