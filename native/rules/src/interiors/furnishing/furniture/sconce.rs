//! A torch in an iron bracket on a wall. Mirrors `renderer/interiors/furniture/sconce.js`.

use crate::interiors::furnishing::{Item, ItemLight, Made};
use world::js_number::{cos, sin};

/// How far out from the wall the flame is, in meters. Same value as in sconce.js.
const REACH: f64 = 0.32;

/// Height of the flame's light, in meters. Same value as in sconce.js.
const LIGHT_HEIGHT: f64 = 2.5;

/// Colour of the torchlight. Same value as in sconce.js.
const LIGHT_COLOR: &str = "#ffb066";

/// How bright the torch is. Same value as in sconce.js.
const LIGHT_POWER: f64 = 5.0;

/// A torch in an iron bracket on a wall. `x` and `z` are where the bracket meets the
/// wall, in meters, and `turn` which way the wall faces, in radians. `lit` is false for a
/// torch that is drawn but casts no light (rooms have more torches than a scene can
/// afford lights for); `None` takes the JavaScript default, lit. It hangs above head
/// height and blocks no one.
pub fn sconce(x: f64, z: f64, turn: f64, lit: Option<bool>) -> Item {
  let lit = lit.unwrap_or(true);
  let tip_x = x + sin(turn) * REACH;
  let tip_z = z + cos(turn) * REACH;

  Item {
    light: lit.then(|| ItemLight::new(tip_x, LIGHT_HEIGHT, tip_z, LIGHT_COLOR, LIGHT_POWER)),
    ..Item::bare(Made::Sconce { x, z, turn, lit })
  }
}
