//! A stone seat. Mirrors `renderer/interiors/yard/seat.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// Length of the seat, in meters. Same value as in seat.js.
const LENGTH: f64 = 2.0;

/// Depth of the seat, in meters. Same value as in seat.js.
const DEPTH: f64 = 0.6;

/// A stone seat at `(x, z)`, in meters, running along x, or along z if `turned`; `None`
/// takes the JavaScript default, along x.
pub fn seat(x: f64, z: f64, turned: Option<bool>) -> Item {
  let turned = turned.unwrap_or(false);
  let w = if turned { DEPTH } else { LENGTH };
  let d = if turned { LENGTH } else { DEPTH };

  Item {
    collider: Some(Collider::new(x, z, w / 2.0, d / 2.0)),
    ..Item::bare(Made::Seat { x, z, turned })
  }
}
