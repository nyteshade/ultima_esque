//! A hearth against the back wall, with a fire in it. Mirrors
//! `renderer/interiors/furniture/hearth.js`.

use crate::interiors::furnishing::{Collider, Item, ItemLight, Made};

/// Half the hearth's depth, in meters. Same value as in hearth.js.
const HALF_DEPTH: f64 = 0.6;

/// Height of the fire's light, in meters. Same value as in hearth.js.
const LIGHT_HEIGHT: f64 = 1.2;

/// How far in front of the hearth its light is, in meters. Same value as in hearth.js.
const LIGHT_FORWARD: f64 = 1.2;

/// Colour of the firelight. Same value as in hearth.js.
const LIGHT_COLOR: &str = "#ff9a4a";

/// How bright the fire is. Same value as in hearth.js.
const LIGHT_POWER: f64 = 13.0;

/// Width along x, in meters, where the plan gives none. Same value as the default of `w` in
/// hearth.js.
const DEFAULT_W: f64 = 2.6;

/// A hearth against the back wall, with a fire in it. `x` and `z` are where it stands, in meters;
/// an argument given as `None` takes the JavaScript default.
pub fn hearth(x: f64, z: f64, w: Option<f64>) -> Item {
  let w = w.unwrap_or(DEFAULT_W);

  Item {
    collider: Some(Collider::new(x, z, w / 2.0, HALF_DEPTH)),
    light: Some(ItemLight::new(
      x,
      LIGHT_HEIGHT,
      z + LIGHT_FORWARD,
      LIGHT_COLOR,
      LIGHT_POWER,
    )),
    ..Item::bare(Made::Hearth { x, z, w })
  }
}
