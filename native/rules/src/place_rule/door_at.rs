//! Which door the avatar stands at. Mirrors `doorAt` in `renderer/place-rule.js`.

use world::js_number::hypot;

/// Where a door is used from: what the rule reads of a `Door` in the JavaScript.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoorReach {
  /// Where to stand to use it, along x, in meters.
  pub x: f64,
  /// Where to stand to use it, along z, in meters.
  pub z: f64,
  /// How near the avatar must be, in meters.
  pub r: f64,
}

/// Finds the door the avatar is standing at, inside a place: the place in `doors` of the
/// first it is within reach of. `x` and `z` are where the avatar is, in meters. Out in
/// the world there are no doors, and so none is found.
pub fn door_at(doors: &[DoorReach], x: f64, z: f64) -> Option<usize> {
  doors
    .iter()
    .position(|door| hypot(door.x - x, door.z - z) < door.r)
}
