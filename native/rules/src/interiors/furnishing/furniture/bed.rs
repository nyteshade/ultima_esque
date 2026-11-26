//! A bed with a blanket and pillow, its head toward -z. Mirrors
//! `renderer/interiors/furniture/bed.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// Half the bed's width, in meters. Same value as in bed.js.
const HALF_WIDTH: f64 = 0.6;

/// Half the bed's length, in meters. Same value as in bed.js.
const HALF_LENGTH: f64 = 1.05;

/// Colour of the blanket, where the plan gives none. Same value as the default of `blanket` in
/// bed.js.
const DEFAULT_BLANKET: &str = "#8a3b34";

/// A bed with a blanket and pillow, its head toward -z. `x` and `z` are where it stands, in
/// meters; an argument given as `None` takes the JavaScript default.
pub fn bed(x: f64, z: f64, blanket: Option<&'static str>) -> Item {
  let blanket = blanket.unwrap_or(DEFAULT_BLANKET);

  Item {
    collider: Some(Collider::new(x, z, HALF_WIDTH, HALF_LENGTH)),
    ..Item::bare(Made::Bed { x, z, blanket })
  }
}
