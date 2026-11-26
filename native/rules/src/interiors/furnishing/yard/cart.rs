//! A handcart. Mirrors `renderer/interiors/yard/cart.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// Half the width of ground it takes, in meters. Same value as in cart.js.
const HALF_WIDTH: f64 = 1.3;

/// Half the length of ground it takes, in meters. Same value as in cart.js.
const HALF_LENGTH: f64 = 1.5;

/// Which way it is turned, in radians, where the plan gives none. Same value as the default of
/// `turn` in cart.js.
const DEFAULT_TURN: f64 = 0.0;

/// A handcart. `x` and `z` are where it stands, in meters; an argument given as `None`
/// takes the JavaScript default.
pub fn cart(x: f64, z: f64, turn: Option<f64>) -> Item {
  let turn = turn.unwrap_or(DEFAULT_TURN);

  Item {
    collider: Some(Collider::new(x, z, HALF_WIDTH, HALF_LENGTH)),
    ..Item::bare(Made::Cart { x, z, turn })
  }
}
