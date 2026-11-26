//! The ground at one vertex.

use crate::color::Rgb;

/// What [`crate::ground_color()`] answers for one vertex.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundCover {
  /// The ground's colour, in linear light.
  pub color: Rgb,
  /// How much of the ground is rock, sand and soil, each 0–1, with whatever is left over
  /// being grass, and then how strongly it glows with heat, 0–1.
  pub surface: [f64; 4],
}
