//! The gulls that sit on a pier's posts by day, shifting from foot to foot. Mirrors
//! `GULL_POSTS`, `GULL_PERCH`, `gullTurn` and `gullShift` in
//! `renderer/harbour-fittings.js`.

use world::js_number::{max, pow, sin};

/// The posts a gull sits on, as how far across the pier and how far along it, in meters.
/// Same values as `GULL_POSTS` in harbour-fittings.js.
pub const GULL_POSTS: [[f64; 2]; 2] = [[-1.05, 4.0], [1.05, 10.0]];

/// How high a gull sits, in meters in the pier's frame: the top of a post. Same value as
/// `GULL_PERCH` in harbour-fittings.js.
pub const GULL_PERCH: f64 = 0.93;

/// The way the first gull faces, in radians. Same value as `GULL_TURN`.
const GULL_TURN: f64 = 1.2;

/// How much farther round each next gull faces, in radians. Same value as
/// `GULL_TURN_APART` in harbour-fittings.js.
const GULL_TURN_APART: f64 = 2.3;

/// How fast a gull shifts from foot to foot, in radians a second. Same value as
/// `GULL_SHIFT_RATE` in harbour-fittings.js.
const GULL_SHIFT_RATE: f64 = 0.9;

/// How far apart in their shifting two gulls are, in radians. Same value as
/// `GULL_SHIFT_APART` in harbour-fittings.js.
const GULL_SHIFT_APART: f64 = 2.0;

/// How far a gull tips to each side, in radians. Same value as `GULL_SHIFT`.
const GULL_SHIFT: f64 = 0.06;

/// How often a gull hops, in radians a second. Same value as `GULL_HOP_RATE`.
const GULL_HOP_RATE: f64 = 0.37;

/// How far apart two gulls' hops are, in radians. Same value as `GULL_HOP_APART`.
const GULL_HOP_APART: f64 = 3.0;

/// How sharp the hop is: the power its wave is raised to. Same value as
/// `GULL_HOP_SHARP` in harbour-fittings.js.
const GULL_HOP_SHARP: f64 = 8.0;

/// How high a gull hops, in meters. Same value as `GULL_HOP` in harbour-fittings.js.
const GULL_HOP: f64 = 0.04;

/// How a gull on its post is shifting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GullShift {
  /// How far it tips to one side, in radians.
  pub tip: f64,
  /// How high it is, in meters in the pier's frame: on its post but for a short hop now
  /// and then.
  pub y: f64,
}

/// The way gull `n`, counted from 0, faces on its post, in radians.
pub fn gull_turn(n: u32) -> f64 {
  GULL_TURN + f64::from(n) * GULL_TURN_APART
}

/// Says how gull `n`, counted from 0, is shifting from foot to foot at the frame's time,
/// in seconds.
pub fn gull_shift(seconds: f64, n: u32) -> GullShift {
  let n = f64::from(n);

  GullShift {
    tip: sin(seconds * GULL_SHIFT_RATE + n * GULL_SHIFT_APART) * GULL_SHIFT,
    y: GULL_PERCH
      + pow(
        max(0.0, sin(seconds * GULL_HOP_RATE + n * GULL_HOP_APART)),
        GULL_HOP_SHARP,
      ) * GULL_HOP,
  }
}
