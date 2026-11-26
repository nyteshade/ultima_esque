//! A brazier: a small bowl of coals on an iron stand. Mirrors
//! `renderer/interiors/furniture/brazier.js`.

use crate::interiors::furnishing::{Collider, Item, ItemLight, Made};

/// The bowl's radius, in meters. Same value as in brazier.js.
const RADIUS: f64 = 0.26;

/// Height of its light, in meters. Same value as in brazier.js.
const LIGHT_HEIGHT: f64 = 1.4;

/// Colour of its light. Same value as in brazier.js.
const LIGHT_COLOR: &str = "#ffb066";

/// How bright it is. Same value as in brazier.js.
const LIGHT_POWER: f64 = 6.0;

/// A brazier: a small bowl of coals on an iron stand. `x` and `z` are where it stands, in meters;
/// an argument given as `None` takes the JavaScript default.
pub fn brazier(x: f64, z: f64) -> Item {
  Item {
    collider: Some(Collider::new(x, z, RADIUS, RADIUS)),
    light: Some(ItemLight::new(x, LIGHT_HEIGHT, z, LIGHT_COLOR, LIGHT_POWER)),
    ..Item::bare(Made::Brazier { x, z })
  }
}
