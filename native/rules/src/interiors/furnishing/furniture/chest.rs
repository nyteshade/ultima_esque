//! A treasure chest with a gilded lid, which glows: what waits at the bottom of a dungeon. Mirrors
//! `renderer/interiors/furniture/chest.js`.

use crate::interiors::furnishing::{Collider, Item, ItemLight, Made};

/// Half the chest's width, in meters. Same value as in chest.js.
const HALF_WIDTH: f64 = 0.7;

/// Half the chest's depth, in meters. Same value as in chest.js.
const HALF_DEPTH: f64 = 0.45;

/// Height of its glow, in meters. Same value as in chest.js.
const LIGHT_HEIGHT: f64 = 1.8;

/// Colour of its glow. Same value as in chest.js.
const LIGHT_COLOR: &str = "#ffd67a";

/// How bright it glows. Same value as in chest.js.
const LIGHT_POWER: f64 = 8.0;

/// A treasure chest with a gilded lid, which glows: what waits at the bottom of a dungeon. `x` and
/// `z` are where it stands, in meters; an argument given as `None` takes the JavaScript default.
pub fn chest(x: f64, z: f64) -> Item {
  Item {
    collider: Some(Collider::new(x, z, HALF_WIDTH, HALF_DEPTH)),
    light: Some(ItemLight::new(x, LIGHT_HEIGHT, z, LIGHT_COLOR, LIGHT_POWER)),
    ..Item::bare(Made::Chest { x, z })
  }
}
