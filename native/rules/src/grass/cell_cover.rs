//! What grows in one cell of ground cover, and the sphere that holds it. Mirrors
//! `CellCover` and `coverBounds` in `renderer/grass/grass-cover.js`.

use super::grass_cell::GrassCell;
use crate::color::Rgb;

/// Side wanted for one cell of ground cover, in meters: small enough that a cell is built
/// within a frame and thrown away soon after it is out of range, large enough that the
/// ground round the avatar is a few hundred cells and not thousands. The side used on a
/// map is [`GrassCell`]'s, the nearest to this that fits the map a whole number of times.
/// Same value as `CELL` in grass-cover.js.
pub const CELL: f64 = 8.0;

/// How far above its root the tallest clump can reach, in meters, for the cell's bounds.
/// Same value as `TALLEST`.
pub const TALLEST: f64 = 1.5;

/// The cell's bounding sphere is this share of the corner-to-corner reach of its box. Same
/// value as `BOUNDS_SHARE`.
pub const BOUNDS_SHARE: f64 = 0.75;

/// One clump of grass, stand of flowers or tuft of crop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoverClump {
  /// Its root: meters east of the cell's corner, above the sea, and south of the cell's
  /// corner.
  pub root: [f64; 3],
  /// How far it is turned, in radians.
  pub turn: f64,
  /// How large it is drawn, 1 for the clump's own size.
  pub scale: f64,
  /// Red, green and blue in linear light, which the clump's own lightness is multiplied
  /// by.
  pub tint: Rgb,
}

/// Everything of one kind that grows in one cell.
#[derive(Debug, Clone, PartialEq)]
pub struct CellCover {
  /// The clumps, in the order they were scattered. Never empty.
  pub clumps: Vec<CoverClump>,
  /// Height of the lowest root, in meters.
  pub low: f64,
  /// Height the tallest clump can reach, in meters.
  pub high: f64,
}

/// The sphere that holds everything a cell grows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoverBounds {
  /// Its middle from the cell's corner: meters east, above the sea, and south.
  pub middle: [f64; 3],
  /// Its radius, in meters.
  pub radius: f64,
}

/// The sphere that holds everything a cell of the size wanted grows between its lowest
/// root, `low`, and the height its tallest clump can reach, `high`, both in meters. Kept
/// for callers written before [`GrassCell::bounds`], which is the one to call: this one
/// is right only on a map whose size [`CELL`] divides.
#[must_use]
pub fn cover_bounds(low: f64, high: f64) -> CoverBounds {
  GrassCell::WANTED.bounds(low, high)
}
