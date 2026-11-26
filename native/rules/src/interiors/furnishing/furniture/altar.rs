//! A stone altar with a glowing crystal floating over it. Mirrors
//! `renderer/interiors/furniture/altar.js`.

use crate::interiors::furnishing::{Collider, Item, ItemLight, Made};

/// Half the altar's width, in meters. Same value as in altar.js.
const HALF_WIDTH: f64 = 0.9;

/// Half the altar's depth, in meters. Same value as in altar.js.
const HALF_DEPTH: f64 = 0.5;

/// Height of the crystal's light, in meters. Same value as in altar.js.
const LIGHT_HEIGHT: f64 = 1.9;

/// How bright the crystal is. Same value as in altar.js.
const LIGHT_POWER: f64 = 10.0;

/// Colour of the crystal and of its light, where the plan gives none. Same value as the default of
/// `glow` in altar.js.
const DEFAULT_GLOW: &str = "#7fe9ff";

/// A stone altar with a glowing crystal floating over it. `x` and `z` are where it stands, in
/// meters; an argument given as `None` takes the JavaScript default.
pub fn altar(x: f64, z: f64, glow: Option<&'static str>) -> Item {
  let glow = glow.unwrap_or(DEFAULT_GLOW);

  Item {
    collider: Some(Collider::new(x, z, HALF_WIDTH, HALF_DEPTH)),
    light: Some(ItemLight::new(x, LIGHT_HEIGHT, z, glow, LIGHT_POWER)),
    ..Item::bare(Made::Altar { x, z, glow })
  }
}
