//! A market stall under an awning, its counter heaped with goods. Mirrors
//! `renderer/interiors/yard/stall.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// Half the stall's width, in meters. Same value as in stall.js.
const HALF_WIDTH: f64 = 1.5;

/// Half the stall's depth, in meters. Same value as in stall.js.
const HALF_DEPTH: f64 = 0.9;

/// Colour of the awning, where the plan gives none. Same value as the default of `awning` in
/// stall.js.
const DEFAULT_AWNING: &str = "#b5483a";

/// A market stall under an awning, its counter heaped with goods. `x` and `z` are where it stands,
/// in meters; an argument given as `None` takes the JavaScript default.
pub fn stall(x: f64, z: f64, awning: Option<&'static str>) -> Item {
  let awning = awning.unwrap_or(DEFAULT_AWNING);

  Item {
    collider: Some(Collider::new(x, z, HALF_WIDTH, HALF_DEPTH)),
    ..Item::bare(Made::Stall { x, z, awning })
  }
}
