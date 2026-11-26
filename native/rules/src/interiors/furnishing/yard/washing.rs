//! A line of washing between two posts, running along x. Mirrors
//! `renderer/interiors/yard/washing.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// How far past each end of the line its post reaches, in meters. Same value as in washing.js.
const POST: f64 = 0.1;

/// Half the depth of ground it takes, in meters. Same value as in washing.js.
const HALF_DEPTH: f64 = 0.12;

/// Length of the line, in meters, where the plan gives none. Same value as the default of `span`
/// in washing.js.
const DEFAULT_SPAN: f64 = 5.0;

/// A line of washing between two posts, running along x. `x` and `z` are where it stands, in
/// meters; an argument given as `None` takes the JavaScript default.
pub fn washing(x: f64, z: f64, span: Option<f64>) -> Item {
  let span = span.unwrap_or(DEFAULT_SPAN);

  Item {
    collider: Some(Collider::new(x, z, span / 2.0 + POST, HALF_DEPTH)),
    ..Item::bare(Made::Washing { x, z, span })
  }
}
