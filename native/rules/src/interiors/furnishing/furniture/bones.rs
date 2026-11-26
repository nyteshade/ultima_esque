//! A scatter of old bones and a skull. Mirrors `renderer/interiors/furniture/bones.js`.

use crate::interiors::furnishing::{Item, Made};

/// A scatter of old bones and a skull. It blocks no one. `x` and `z` are where it stands, in
/// meters; an argument given as `None` takes the JavaScript default.
pub fn bones(x: f64, z: f64) -> Item {
  Item {
    ..Item::bare(Made::Bones { x, z })
  }
}
