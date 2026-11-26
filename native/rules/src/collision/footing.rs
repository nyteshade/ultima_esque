//! What there is to stand on at a point.

use super::surface::Surface;

/// What there is to stand on at a point. Mirrors the `Footing` typedef in collision.js.
///
/// The ground slopes; a floe and a deck are level, and going from any one of the three
/// to another is a step up or down, not a slope.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Footing {
  /// Height to stand at, in tiles above sea level.
  pub height: f64,
  /// What is underfoot.
  pub surface: Surface,
}
