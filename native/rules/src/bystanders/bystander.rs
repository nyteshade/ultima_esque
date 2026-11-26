//! One person standing about the open world.

use super::trade::Trade;

/// Someone who stands at their work where the avatar can speak to them. Mirrors the
/// `Bystander` typedef in bystanders.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bystander {
  /// Where they stand, across the map, in tiles.
  pub x: f64,
  /// Where they stand, down the map, in tiles.
  pub y: f64,
  /// A number of their own, which settles what they look like and what they say. A
  /// whole number, kept as the double the JavaScript holds.
  pub key: f64,
  /// What they are doing there.
  pub trade: Trade,
}
