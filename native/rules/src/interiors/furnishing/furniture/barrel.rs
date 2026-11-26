//! A barrel. Mirrors `renderer/interiors/furniture/barrel.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// The barrel's radius, in meters. Same value as in barrel.js.
const RADIUS: f64 = 0.42;

/// A barrel. `x` and `z` are where it stands, in meters; an argument given as `None`
/// takes the JavaScript default.
pub fn barrel(x: f64, z: f64) -> Item {
  Item {
    collider: Some(Collider::new(x, z, RADIUS, RADIUS)),
    ..Item::bare(Made::Barrel { x, z })
  }
}
