//! A clipped hedge. Mirrors `renderer/interiors/yard/hedge.js`.

use crate::interiors::furnishing::{Collider, Item, Made};

/// A clipped hedge. `x` and `z` are where it stands, in meters; an argument given as `None`
/// takes the JavaScript default.
pub fn hedge(x: f64, z: f64, w: f64, d: f64) -> Item {
  Item {
    collider: Some(Collider::new(x, z, w / 2.0, d / 2.0)),
    ..Item::bare(Made::Hedge { x, z, w, d })
  }
}
