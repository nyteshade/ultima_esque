//! A piece of furniture stood in a building.

use crate::furniture::Piece;

/// One piece of furniture and where it stands in its building.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
  /// The piece.
  pub piece: Piece,
  /// Which storey it stands on.
  pub storey: usize,
  /// Its middle: x in the building, in metres.
  pub x: f64,
  /// Its middle: z in the building.
  pub z: f64,
  /// How it is turned about the vertical, in radians. A piece's front faces south (+z)
  /// until it is turned; a quarter turn carries that to the east.
  pub turn: f64,
  /// How far above the storey's floor it stands, in metres: 0 for anything on the floor,
  /// the height of a table top for a candle on a table.
  pub lift: f64,
}
