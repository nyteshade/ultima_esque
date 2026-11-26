//! A place given in a pier's own frame, turned onto the map. Mirrors the pair of
//! expressions `shore.x + across * cos + along * sin` and `shore.y - across * sin +
//! along * cos` that `anglerOf` and `lightkeeperOf` in bystanders.js each write out.

use crate::harbour_site::Shore;
use crate::spot::Spot;
use world::js_number::{cos, sin};

/// Where a point lies on the map, in tiles, given how far it is across and along a pier
/// from where the pier meets the shore, in tiles. The pier runs out along its own +z,
/// turned by `shore.turn` about the vertical.
pub(crate) fn from_pier(shore: &Shore, across: f64, along: f64) -> Spot {
  Spot {
    x: shore.x + across * cos(shore.turn) + along * sin(shore.turn),
    y: shore.y - across * sin(shore.turn) + along * cos(shore.turn),
  }
}
