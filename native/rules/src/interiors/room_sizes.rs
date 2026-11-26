//! The sizes a roofed room is built to. Mirrors `renderer/interiors/room-sizes.js`.

use super::place_side::place_side;
use crate::rules_error::RulesError;
use world::js_number::{max, min, round, to_int32};
use world::rng::hash_ints;

/// Width of the doorway in the front wall, in meters. Same value as `DOOR_WIDTH`.
pub const DOOR_WIDTH: f64 = 2.2;

/// Height of the doorway in the front wall, in meters. Same value as `DOOR_HEIGHT`.
pub const DOOR_HEIGHT: f64 = 2.8;

/// Thickness of a room's walls, in meters. Same value as `WALL_THICK`.
pub const WALL_THICK: f64 = 0.4;

/// How far the first pair of windows is from the back wall, in meters. Same value as
/// `FIRST_WINDOW`.
const FIRST_WINDOW: f64 = 2.2;

/// How far apart the windows along a side wall are, in meters. Same value as
/// `WINDOW_SPACING`.
const WINDOW_SPACING: f64 = 3.6;

/// How much wall there must be between the last window and the front wall, in meters.
/// Same value as `LAST_WINDOW_CLEAR`.
const LAST_WINDOW_CLEAR: f64 = 1.5;

/// How far the first roof beam is from the back wall, in meters. Same value as
/// `FIRST_BEAM`.
const FIRST_BEAM: f64 = 1.5;

/// How far apart the roof beams are, in meters. Same value as `BEAM_SPACING`.
const BEAM_SPACING: f64 = 3.0;

/// The side of a flagstone, as near as the room allows, in meters. Same value as
/// `FLAGSTONE`.
const FLAGSTONE: f64 = 1.3;

/// The gap left between flagstones, in meters. Same value as `FLAG_GAP`.
const FLAG_GAP: f64 = 0.04;

/// The fewest flagstones along either side of a floor. Same value as `FEWEST_FLAGS`.
const FEWEST_FLAGS: f64 = 2.0;

/// How light the most worn flagstone is, as a share of the floor's colour. Same value
/// as `FLAG_DARKEST`.
const FLAG_DARKEST: f64 = 0.9;

/// How much lighter than that the least worn one is. Same value as `FLAG_RANGE`.
const FLAG_RANGE: f64 = 0.2;

/// What the number of flagstones across is multiplied by in a flagstone's hash. Same
/// value as the `31` in `flagstone`.
const ACROSS_WEIGHT: f64 = 31.0;

/// The lowest a window's middle is above the floor, in meters, the share of the wall's
/// height it is at in a high room, and how far below the top of the wall it stays. Same
/// values as in `sillHeight`.
const SILL_LOWEST: f64 = 1.7;
/// See [`SILL_LOWEST`].
const SILL_SHARE: f64 = 0.42;
/// See [`SILL_LOWEST`].
const SILL_BELOW_TOP: f64 = 1.6;

/// The tallest a window's glass is, in meters, and the share of the wall's height it is
/// in a low room. Same values as in `glassHeight`.
const GLASS_TALLEST: f64 = 1.8;
/// See [`GLASS_TALLEST`].
const GLASS_SHARE: f64 = 0.3;

/// One flagstone of a floor: where it lies, how big it is and how worn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flagstone {
  /// Its middle along x, in meters.
  pub x: f64,
  /// Its middle along z, in meters.
  pub z: f64,
  /// Its width along x, in meters.
  pub w: f64,
  /// Its depth along z, in meters.
  pub d: f64,
  /// The share of the floor's colour it is painted, from 0.9 up to 1.1.
  pub worn: f64,
}

/// One stretch of the walls that close a room in: its size and its middle, in meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallSlab {
  /// Size along x.
  pub w: f64,
  /// Height.
  pub h: f64,
  /// Size along z.
  pub d: f64,
  /// Middle along x.
  pub x: f64,
  /// Middle above the floor.
  pub y: f64,
  /// Middle along z.
  pub z: f64,
}

/// Works out where along a room's side walls its windows are: the z of each pair, one in
/// each side wall, for a room `d` meters deep. The windows are counted, each one's place
/// worked out from its number, so the list is as long as the room is deep: empty for a
/// room too shallow for a window.
///
/// # Errors
///
/// [`RulesError::NoSuchSide`] when the depth is not a length a place may have.
pub fn window_rows(d: f64) -> Result<Vec<f64>, RulesError> {
  let d = place_side(d, "A room's depth")?;
  let mut rows = Vec::new();
  let mut row = 0.0;

  while -d / 2.0 + FIRST_WINDOW + row * WINDOW_SPACING < d / 2.0 - LAST_WINDOW_CLEAR {
    rows.push(-d / 2.0 + FIRST_WINDOW + row * WINDOW_SPACING);
    row += 1.0;
  }

  Ok(rows)
}

/// Height of the middle of a room's windows above the floor, in meters, for walls `h`
/// meters high.
pub fn sill_height(h: f64) -> f64 {
  min(h - SILL_BELOW_TOP, max(SILL_LOWEST, h * SILL_SHARE))
}

/// Height of the glass of a room's windows, in meters, for walls `h` meters high.
pub fn glass_height(h: f64) -> f64 {
  min(GLASS_TALLEST, h * GLASS_SHARE)
}

/// Works out where a room's roof beams cross it: the z of each, in meters, back wall
/// first, for a room `d` meters deep. The beams are counted, each one's place worked out
/// from its number, as the windows are.
///
/// # Errors
///
/// [`RulesError::NoSuchSide`] when the depth is not a length a place may have.
pub fn beam_rows(d: f64) -> Result<Vec<f64>, RulesError> {
  let d = place_side(d, "A room's depth")?;
  let mut rows = Vec::new();
  let mut row = 0.0;

  while -d / 2.0 + FIRST_BEAM + row * BEAM_SPACING < d / 2.0 {
    rows.push(-d / 2.0 + FIRST_BEAM + row * BEAM_SPACING);
    row += 1.0;
  }

  Ok(rows)
}

/// Works out how many flagstones a stone floor `w` by `d` meters is laid in: along x and
/// along z.
///
/// # Errors
///
/// [`RulesError::NoSuchSide`] when the width or the depth is not a length a place may
/// have.
pub fn flag_grid(w: f64, d: f64) -> Result<(f64, f64), RulesError> {
  let w = place_side(w, "A floor's width")?;
  let d = place_side(d, "A floor's depth")?;

  Ok((
    max(FEWEST_FLAGS, round(w / FLAGSTONE)),
    max(FEWEST_FLAGS, round(d / FLAGSTONE)),
  ))
}

/// Says where flagstone `i` along x and `j` along z, both from 0, lies in a floor `w` by
/// `d` meters, how big it is and how worn.
///
/// # Errors
///
/// [`RulesError::NoSuchSide`] when the width or the depth is not a length a place may
/// have.
pub fn flagstone(i: f64, j: f64, w: f64, d: f64) -> Result<Flagstone, RulesError> {
  let (across, down) = flag_grid(w, d)?;
  let key = hash_ints(&[
    to_int32(i),
    to_int32(j),
    to_int32(across * ACROSS_WEIGHT + down),
  ]);

  Ok(Flagstone {
    x: (i + 0.5) * w / across - w / 2.0,
    z: (j + 0.5) * d / down - d / 2.0,
    w: w / across - FLAG_GAP,
    d: d / down - FLAG_GAP,
    worn: FLAG_DARKEST + FLAG_RANGE * (f64::from(key) / world::js_number::TWO_POW_32),
  })
}

/// Lists the stretches of wall that close in a room `w` by `d` meters with walls `h`
/// meters high: the back wall, the two sides, the front wall to either side of the
/// doorway and the lintel over it.
pub fn room_walls(w: f64, d: f64, h: f64) -> [WallSlab; 6] {
  let thick = WALL_THICK;
  let side = (w - DOOR_WIDTH) / 2.0;
  let front = d / 2.0 + thick / 2.0;
  let slab = |w, h, d, x, y, z| WallSlab { w, h, d, x, y, z };

  [
    slab(
      w + thick * 2.0,
      h,
      thick,
      0.0,
      h / 2.0,
      -d / 2.0 - thick / 2.0,
    ),
    slab(thick, h, d, -w / 2.0 - thick / 2.0, h / 2.0, 0.0),
    slab(thick, h, d, w / 2.0 + thick / 2.0, h / 2.0, 0.0),
    slab(side, h, thick, -(DOOR_WIDTH + side) / 2.0, h / 2.0, front),
    slab(side, h, thick, (DOOR_WIDTH + side) / 2.0, h / 2.0, front),
    slab(
      DOOR_WIDTH,
      h - DOOR_HEIGHT,
      thick,
      0.0,
      (h + DOOR_HEIGHT) / 2.0,
      front,
    ),
  ]
}
