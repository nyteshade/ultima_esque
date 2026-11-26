//! A tree: a trunk and limbs under a crown of leaf clusters. Mirrors
//! `renderer/interiors/yard/tree.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// Half the width of ground the trunk takes, in meters. Same value as in tree.js.
const TRUNK: f64 = 0.35;

/// Height, in meters, where the plan gives none. Same value as the default of `height` in tree.js.
const DEFAULT_HEIGHT: f64 = 6.0;

/// Any number, 0–1, to make this tree differ from the next, where the plan gives none. Same value
/// as the default of `vary` in tree.js.
const DEFAULT_VARY: f64 = 0.5;

/// A tree: a trunk and limbs under a crown of leaf clusters. `x` and `z` are where it stands, in
/// meters; an argument given as `None` takes the JavaScript default.
pub fn tree(x: f64, z: f64, height: Option<f64>, vary: Option<f64>) -> Item {
  let height = height.unwrap_or(DEFAULT_HEIGHT);
  let vary = vary.unwrap_or(DEFAULT_VARY);

  Item {
    collider: Some(Collider::new(x, z, TRUNK, TRUNK)),
    ..Item::bare(Made::Tree { x, z, height, vary })
  }
}
