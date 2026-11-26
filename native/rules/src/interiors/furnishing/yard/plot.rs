//! A kitchen garden in rows. Mirrors `renderer/interiors/yard/plot.js`.

use crate::interiors::furnishing::{Item, Made, Patch};

/// A kitchen garden in rows. Nothing else grows on it. `x` and `z` are where it stands, in meters;
/// an argument given as `None` takes the JavaScript default.
pub fn plot(x: f64, z: f64, w: f64, d: f64) -> Item {
  Item {
    paved: Some(Patch::new(x, z, w / 2.0, d / 2.0)),
    ..Item::bare(Made::Plot { x, z, w, d })
  }
}
