//! A street lamp: a lantern on a post. Mirrors `renderer/interiors/yard/lamp.js`.

use crate::interiors::furnishing::{Collider, Item, Made, Point};

/// Half the post's width, in meters. Same value as in lamp.js.
const RADIUS: f64 = 0.12;

/// Height of the lantern, in meters. Same value as in lamp.js.
const LANTERN_HEIGHT: f64 = 3.1;

/// A street lamp: a lantern on a post. Its glass glows after dark and it lights the ground around
/// it. `x` and `z` are where it stands, in meters; an argument given as `None` takes the
/// JavaScript default.
pub fn lamp(x: f64, z: f64) -> Item {
  Item {
    collider: Some(Collider::new(x, z, RADIUS, RADIUS)),
    lamp: Some(Point::new(x, LANTERN_HEIGHT, z)),
    ..Item::bare(Made::Lamp { x, z })
  }
}
