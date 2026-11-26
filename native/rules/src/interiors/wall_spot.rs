//! Places on a wall. Mirrors `renderer/interiors/wall-spot.js`.

use super::furnishing::Point;
use std::f64::consts::PI;
use world::js_number::{cos, sin};

/// The turn that faces a window out of the south side of a building, in radians about
/// the vertical axis. Same value as `FACING.south` in wall-spot.js.
pub const FACING_SOUTH: f64 = 0.0;

/// The same for the east side. Same value as `FACING.east`.
pub const FACING_EAST: f64 = PI / 2.0;

/// The same for the north side. Same value as `FACING.north`.
pub const FACING_NORTH: f64 = PI;

/// The same for the west side. Same value as `FACING.west`.
pub const FACING_WEST: f64 = -PI / 2.0;

/// Finds a point given relative to a place `(x, y, z)` on a wall, however the wall is
/// turned. `turn` is which way the wall faces, in radians; the offsets are given as if
/// it faced south: `lx` along it, `ly` up, `lz` out of it. Everything is in meters.
pub fn wall_spot(x: f64, y: f64, z: f64, turn: f64, lx: f64, ly: f64, lz: f64) -> Point {
  let cos = cos(turn);
  let sin = sin(turn);

  Point::new(x + lx * cos + lz * sin, y + ly, z - lx * sin + lz * cos)
}
