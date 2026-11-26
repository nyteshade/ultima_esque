//! A place on the map.

/// A place on the map, in tiles, as the site rules answer it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
  /// Across the map, in tiles.
  pub x: f64,
  /// Down the map, in tiles.
  pub y: f64,
}
