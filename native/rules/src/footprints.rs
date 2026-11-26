//! The avatar's footprints in snow and sand: when a print is left, where, under which foot
//! and which way it points. Mirrors `renderer/footprint-trail.js`, by which
//! `renderer/footprints.js` draws.

use world::js_number::{atan2, hypot};
use world::wrap::nearest_copy;

/// How many prints stay on the ground before the oldest is smoothed over. Same value as
/// `PRINTS` in footprint-trail.js. It is even, which [`FootprintTrail`] leans on to tell
/// the left foot from the right.
pub const PRINTS: usize = 90;

/// Distance walked between one print and the next, in meters. Same value as `STRIDE`.
pub const STRIDE: f64 = 0.75;

/// Ground soft enough to take a print, by terrain ID. Same values as `SOFT`.
pub const SOFT: [&str; 3] = ["snow", "desert", "tundra"];

/// A move of more than this in one call, in meters, is not a step: the avatar was put
/// somewhere else (a door, a seam of the map), and the trail starts again from there. Same
/// value as `NOT_A_STEP`.
pub const NOT_A_STEP: f64 = 5.0;

/// How far to the side of the avatar's path each foot comes down, in meters. Same value as
/// `FOOT_APART`.
pub const FOOT_APART: f64 = 0.14;

/// How far above the ground a print is drawn, in meters, so the ground does not hide it.
/// Same value as `PRINT_LIFT`.
pub const PRINT_LIFT: f64 = 0.03;

/// A print is a disc of this radius, in meters, with [`PRINT_DISC_SIDES`] straight sides,
/// drawn [`PRINT_ACROSS`] as wide and [`PRINT_ALONG`] as long: 6.5 cm by 15 cm from its
/// middle. Same values as `PRINT_DISC`, `PRINT_DISC_SIDES`, `PRINT_ACROSS` and
/// `PRINT_ALONG`.
pub const PRINT_DISC: f64 = 0.5;
/// See [`PRINT_DISC`].
pub const PRINT_DISC_SIDES: u32 = 10;
/// See [`PRINT_DISC`].
pub const PRINT_ACROSS: f64 = 0.13;
/// See [`PRINT_DISC`].
pub const PRINT_ALONG: f64 = 0.3;

/// Colour of a print, as red, green and blue bytes. Same value as `PRINT_COLOR`
/// (`#3a3f4a`).
pub const PRINT_COLOR: [u8; 3] = [0x3a, 0x3f, 0x4a];

/// How much of the ground under it a print hides, 0–1. Same value as `PRINT_OPACITY`.
pub const PRINT_OPACITY: f64 = 0.45;

/// The feet a walker has: prints fall under one and then the other. Same value as the
/// `next % 2` in `createFootprintTrail`.
const FEET: usize = 2;

/// One print left on the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Footprint {
  /// Which of the [`PRINTS`] this one takes the place of.
  pub slot: usize,
  /// Middle of the print, in meters east.
  pub x: f64,
  /// Middle of the print, in meters south.
  pub z: f64,
  /// Which way the foot was going, in radians: 0 is south, a quarter turn is east.
  pub turn: f64,
  /// How many prints are on the ground with this one, [`PRINTS`] at most.
  pub count: usize,
}

/// The trail of left and right prints that follows the avatar, the newest taking the
/// place of the oldest: `createFootprintTrail` in footprint-trail.js.
#[derive(Debug, Clone, PartialEq)]
pub struct FootprintTrail {
  /// How far the map runs before it repeats, east and south, in meters.
  map_meters: [f64; 2],
  /// Where the avatar was when the last stride was counted, in meters east and south. Not
  /// a number until the first call.
  last: [f64; 2],
  /// Which of the [`PRINTS`] the next print takes the place of. The JavaScript counts
  /// every print ever left and takes remainders; since [`PRINTS`] is even, this remainder
  /// is odd exactly when that count is, and it cannot run out of numbers.
  next: usize,
  /// How many prints are on the ground, [`PRINTS`] at most.
  count: usize,
}

impl FootprintTrail {
  /// No prints yet, and nowhere to measure the first stride from. `map_meters` is how far
  /// the map runs before it repeats, east and south, in meters.
  #[must_use]
  pub fn new(map_meters: [f64; 2]) -> Self {
    Self {
      map_meters,
      last: [f64::NAN; 2],
      next: 0,
      count: 0,
    }
  }

  /// Call each frame with the avatar's position, in meters east and south, wrapped or not,
  /// the ID of the terrain underfoot and whether the avatar is on foot. Gives the print
  /// left this frame, or `None` on a frame that leaves none.
  ///
  /// Prints are [`STRIDE`] apart along the avatar's path whatever the frame's length: each
  /// is left a stride on from the one before, not where the frame that found the stride
  /// run out happened to end. One print is left a call; a call that covers several
  /// strides leaves the last whole one and lets the others go.
  pub fn step(&mut self, x: f64, z: f64, terrain: &str, walking: bool) -> Option<Footprint> {
    let [last_x, last_z] = self.last;
    let [map_width, map_depth] = self.map_meters;
    // Measured from the copy of the last print's place that is nearest the avatar, which
    // is that place itself unless a seam of the map was crossed since.
    let dx = x - nearest_copy(last_x, x, map_width);
    let dz = z - nearest_copy(last_z, z, map_depth);
    let far = hypot(dx, dz);

    if far.is_nan() || far > NOT_A_STEP {
      self.last = [x, z];

      return None;
    }

    if far < STRIDE {
      return None;
    }

    // The foot came down a whole number of strides on from the last, short of where the
    // avatar now is by what it has walked into the next stride.
    let short = far % STRIDE;
    let [foot_x, foot_z] = [x - dx / far * short, z - dz / far * short];

    self.last = [foot_x, foot_z];

    if !walking || !SOFT.contains(&terrain) {
      return None;
    }

    let side = if self.next.is_multiple_of(FEET) {
      FOOT_APART
    } else {
      -FOOT_APART
    };
    let slot = self.next;

    self.next = (self.next + 1) % PRINTS;
    self.count = (self.count + 1).min(PRINTS);

    Some(Footprint {
      slot,
      x: foot_x + dz / far * side,
      z: foot_z - dx / far * side,
      turn: atan2(dx, dz),
      count: self.count,
    })
  }
}
