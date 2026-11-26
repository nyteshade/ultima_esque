//! How the map is divided into squares for placing herds.

use world::Manifest;
use world::js_number::round;

use crate::map_repeat::repeat_fitting;

/// Side wanted for the squares the map is divided into for placing herds, in tiles: room
/// for one herd's roaming (22 m, a little over four tiles across on Meridian) with
/// several times that of empty country between one herd and the next. [`herd_squares`]
/// fits it to the map, so the squares need not be exactly this. Same value as
/// `HERD_RANGE` in herd-range.js.
pub const HERD_RANGE: f64 = 32.0;

/// How the map is divided into squares for placing herds: `HerdSquares` in herd-range.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HerdSquares {
  /// How many squares there are from west to east: a whole number, at least 1.
  pub across: f64,
  /// How many there are from north to south: a whole number, at least 1.
  pub down: f64,
  /// How far a square runs west to east, in tiles.
  pub width: f64,
  /// How far it runs north to south, in tiles.
  pub height: f64,
}

/// Divides a map into squares for placing herds: each as near [`HERD_RANGE`] on a side as
/// fits the map a whole number of times each way, by the one rule of `map_repeat`. So the
/// squares, and the herds in them, are the same a whole map east or south on a map of
/// any size. On a map that is not square the "squares" are a little oblong. Mirrors
/// `herdSquares`.
#[must_use]
pub fn herd_squares(manifest: &Manifest) -> HerdSquares {
  let (map_width, map_height) = (
    f64::from(manifest.width_tiles),
    f64::from(manifest.height_tiles),
  );
  let width = repeat_fitting(HERD_RANGE, map_width);
  let height = repeat_fitting(HERD_RANGE, map_height);

  HerdSquares {
    // Whole numbers but for the last place of the division: rounded, they are whole.
    across: round(map_width / width),
    down: round(map_height / height),
    width,
    height,
  }
}
