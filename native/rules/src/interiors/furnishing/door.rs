//! A way out of a place or further in.

use crate::interiors::PlaceKey;

/// A way out of a place or further in. Mirrors the `Door` typedef in
/// `renderer/interiors/interior.js`.
#[derive(Debug, Clone, PartialEq)]
pub struct Door {
  /// Where to stand to use it, along x, in meters.
  pub x: f64,
  /// Where to stand to use it, along z, in meters.
  pub z: f64,
  /// How near the avatar must be, in meters.
  pub r: f64,
  /// The place it leads into, or `None` to go back out to wherever the avatar came from.
  pub to: Option<PlaceKey>,
  /// What using it does, phrased to follow "Press E to".
  pub label: String,
}
