//! The small things a level's plan lists: flagstones, steps and pools.

use crate::interiors::furnishing::Point;

/// One flagstone of a built floor: its middle, in meters, and the share of the floor's
/// colour it is painted before the floor's own lift.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelFlag {
  /// Middle along x.
  pub x: f64,
  /// Middle along z.
  pub z: f64,
  /// How worn it is, from 0.82 up to 1.12.
  pub worn: f64,
}

/// One step of the stair at the way up: its middle and its height, in meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelStep {
  /// Where its middle is.
  pub at: Point,
  /// How high it is.
  pub h: f64,
}

/// A pool of standing water in a cave: its middle and its size, in meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelPool {
  /// Middle along x.
  pub x: f64,
  /// Middle along z.
  pub z: f64,
  /// Half its size along x.
  pub wide: f64,
  /// Half its size along z.
  pub long: f64,
}
