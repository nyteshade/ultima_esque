//! The aurora: when it shows and how bright, where its curtains hang, how they fold, and
//! how each brightens and fades. Mirrors `renderer/weather/aurora-curtains.js`.

use world::js_number::{cos, max, min, pow, sin};
use world::rng::Mulberry32;

/// Width of the painted curtain, in texels: one ray to each texel across. Same value as
/// `RAYS` in aurora-curtains.js.
pub const RAYS: u32 = 512;

/// Height of the painted curtain, in texels. Same value as `RAY_TEXELS`.
pub const RAY_TEXELS: u32 = 128;

/// Seed the rays' brightnesses are drawn from. Same value as `RAY_SEED`.
const RAY_SEED: u32 = 2718;

/// The brightness the first ray follows. Same value as `RAY_START`.
const RAY_START: f64 = 0.5;

/// Each ray is as bright as the one before it, give or take up to half of this. Same
/// value as `RAY_STEP`.
const RAY_STEP: f64 = 0.3;

/// No ray is dimmer than this, nor brighter than 1. Same value as `RAY_DIMMEST`.
const RAY_DIMMEST: f64 = 0.08;

/// The middle of a draw from 0 up to 1, taken off to make it a draw either way. Same
/// value as the `0.5` in `rng() - 0.5`.
const HALF: f64 = 0.5;

/// Where down a ray its brightness is set, 0 at the top to 1 at the bottom, and how much
/// of the ray's own brightness it has there: clear at the top, strongest low down, and
/// clear again at the very bottom. Same values as `RAY_STOPS`.
pub const RAY_STOPS: [[f64; 2]; 4] = [[0.0, 0.0], [0.72, 0.5], [0.9, 1.0], [1.0, 0.0]];

/// How long a curtain is, in meters. Same value as `CURTAIN_LENGTH`.
pub const CURTAIN_LENGTH: f64 = 3600.0;

/// How tall a curtain is, in meters. Same value as `CURTAIN_HEIGHT`.
pub const CURTAIN_HEIGHT: f64 = 700.0;

/// How many upright strips a curtain is folded from. Same value as `CURTAIN_STRIPS`.
pub const CURTAIN_STRIPS: u32 = 60;

/// One curtain of the aurora.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Curtain {
  /// Its colour, as sRGB bytes.
  pub color: [u8; 3],
  /// Which way it lies from the eye, in radians: 0 is north, positive toward the east.
  pub turn: f64,
  /// How far off it hangs, in meters.
  pub far: f64,
  /// How high its middle is above the eye, in meters.
  pub lift: f64,
}

/// The curtains, nearest first. Same values as `CURTAINS`.
pub const CURTAINS: [Curtain; 3] = [
  Curtain {
    color: [0x58, 0xff, 0xa0],
    turn: 0.2,
    far: 2300.0,
    lift: 900.0,
  },
  Curtain {
    color: [0x7a, 0xff, 0xd0],
    turn: -0.5,
    far: 2600.0,
    lift: 1150.0,
  },
  Curtain {
    color: [0xb0, 0x7a, 0xff],
    turn: 0.9,
    far: 2800.0,
    lift: 1400.0,
  },
];

/// One wave of something that differs from curtain to curtain: a fold along a curtain's
/// length, or a swing of its brightness in time.
struct Wave {
  /// How fast the wave runs: radians from end to end of a curtain for a fold, radians a
  /// second for a swing of brightness.
  rate: f64,
  /// How many radians each curtain is on from the one before.
  apart: f64,
  /// How far the wave swings either way: meters for a fold, a share of the aurora's
  /// brightness for a swing.
  swing: f64,
}

impl Wave {
  /// The wave at `along` (a place on the curtain or a time) for curtain number `index`.
  /// Written in the order `curtainFold` writes it: the sine, then its size.
  fn fold(&self, along: f64, index: f64) -> f64 {
    sin(along * self.rate + index * self.apart) * self.swing
  }

  /// The same wave written in the order `curtainGlow` writes it: its size, then the sine.
  fn swell(&self, along: f64, index: f64) -> f64 {
    self.swing * sin(along * self.rate + index * self.apart)
  }
}

/// A curtain's two folds. Same values as `FOLDS`.
const FOLDS: [Wave; 2] = [
  Wave {
    rate: 9.0,
    apart: 2.0,
    swing: 220.0,
  },
  Wave {
    rate: 23.0,
    apart: 1.0,
    swing: 60.0,
  },
];

/// How fast the rays slide along the curtains, in curtain lengths a second. Same value as
/// `RAY_SLIDE`.
pub const RAY_SLIDE: f64 = 0.004;

/// A curtain's brightness, as a share of the aurora's, before its swell and shimmer are
/// added. Same value as `GLOW_MIDDLE`.
const GLOW_MIDDLE: f64 = 0.35;

/// The slow swell of a curtain's brightness. Same values as `SWELL`.
const SWELL: Wave = Wave {
  rate: 0.23,
  apart: 2.1,
  swing: 0.3,
};

/// The quicker shimmer of a curtain's brightness. Same values as `SHIMMER`.
const SHIMMER: Wave = Wave {
  rate: 0.7,
  apart: 1.0,
  swing: 0.15,
};

/// An aurora fainter than this, 0–1, is not drawn. Same value as `AURORA_SHOWS_FROM`.
pub const AURORA_SHOWS_FROM: f64 = 0.01;

/// The aurora is seen poleward of this latitude, 0 at the equator to 1 at a pole. Same
/// value as `AURORA_FROM_LATITUDE`.
pub const AURORA_FROM_LATITUDE: f64 = 0.62;

/// The aurora gains this much brightness for each unit of latitude beyond
/// [`AURORA_FROM_LATITUDE`], until it is full. Same value as `LATITUDE_GAIN`.
const LATITUDE_GAIN: f64 = 3.2;

/// The aurora is as bright as it gets from this latitude to the pole: where the gain has
/// brought it to 1, which is 0.9325. Left to run on, the gain would give 1.216 at a pole,
/// more light than a curtain has. Same sum as `AURORA_FULL_FROM_LATITUDE`.
pub const AURORA_FULL_FROM_LATITUDE: f64 = AURORA_FROM_LATITUDE + 1.0 / LATITUDE_GAIN;

/// Night counts raised to this power, so dusk shows no aurora. Same value as
/// `NIGHT_POWER`.
const NIGHT_POWER: f64 = 3.0;

/// How bright the aurora is: on clear nights, toward the poles. 0 for none to 1, which it
/// is on a cloudless night from [`AURORA_FULL_FROM_LATITUDE`] to the pole. `day` is how much it is day, 0–1, `cover` how much of the sky
/// cloud hides, 0–1, `latitude` 0 at the equator to 1 at a pole, and `hidden` true under
/// a roof or under ground. Goes through `Math.pow`.
#[must_use]
pub fn aurora_strength(day: f64, cover: f64, latitude: f64, hidden: bool) -> f64 {
  if hidden {
    return 0.0;
  }

  pow(1.0 - day, NIGHT_POWER)
    * (1.0 - cover)
    * min(
      1.0,
      max(0.0, latitude - AURORA_FROM_LATITUDE) * LATITUDE_GAIN,
    )
}

/// How bright each ray of the painted curtain is: one brightness, [`RAY_DIMMEST`] to 1,
/// for each of the [`RAYS`], from one end of the curtain to the other.
#[must_use]
pub fn ray_glows() -> Vec<f64> {
  let mut rng = Mulberry32::new(RAY_SEED);
  let mut glow = RAY_START;

  (0..RAYS)
    .map(|_| {
      glow = min(
        1.0,
        max(RAY_DIMMEST, glow + (rng.next_f64() - HALF) * RAY_STEP),
      );

      glow
    })
    .collect()
}

/// How far a point of a curtain is folded out of the flat, in meters toward the eye (away
/// when negative). `along` is where along the curtain, -0.5 at one end to 0.5 at the
/// other, and `index` which curtain, counted from 0.
#[must_use]
pub fn curtain_fold(along: f64, index: u32) -> f64 {
  let [wide, fine] = &FOLDS;
  let index = f64::from(index);

  wide.fold(along, index) + fine.fold(along, index)
}

/// Where a curtain hangs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurtainPlace {
  /// Its middle, in meters east of the eye.
  pub x: f64,
  /// Its middle, in meters above the eye.
  pub y: f64,
  /// Its middle, in meters south of the eye.
  pub z: f64,
  /// How far it is turned about the upright axis, in radians, so that it lies across the
  /// line of sight.
  pub turn: f64,
}

/// Where `curtain` hangs. Mirrors `curtainPlace`.
#[must_use]
pub fn curtain_place(curtain: &Curtain) -> CurtainPlace {
  CurtainPlace {
    x: sin(curtain.turn) * curtain.far,
    y: curtain.lift,
    z: -cos(curtain.turn) * curtain.far,
    turn: -curtain.turn,
  }
}

/// How much of its light a curtain adds to the picture at a moment; never below 0, since
/// a curtain is added to the picture and a brightness below nothing would take light out
/// of the sky. `strength` is how bright the aurora is ([`aurora_strength`]), `seconds`
/// the time and `index` which curtain, counted from 0.
#[must_use]
pub fn curtain_glow(strength: f64, seconds: f64, index: u32) -> f64 {
  let index = f64::from(index);
  let swell = SWELL.swell(seconds, index);
  let shimmer = SHIMMER.swell(seconds, index);

  strength * max(0.0, GLOW_MIDDLE + swell + shimmer)
}
