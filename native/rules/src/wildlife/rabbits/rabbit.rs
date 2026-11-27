//! One rabbit and the frame it lives through.

use std::f64::consts::PI;

use world::js_number::{cos, hypot, sin};
use world::wrap::nearest_copy;

use super::rabbit_land::RabbitLand;
use crate::facing::facing;
use crate::frame_step::frame_length;
use crate::map_repeat::wave_number_fitting;

/// How near the avatar may come before a rabbit runs, in meters. Same value as `NERVE` in
/// rabbit-warren.js.
const NERVE: f64 = 7.0;

/// How far off a rabbit is given up and found again somewhere nearer, in meters. Same
/// value as `LOST`.
const LOST: f64 = 60.0;

/// A whole turn is this many half turns. Same value as the `2` in `Math.PI * 2`.
const HALF_TURNS: f64 = 2.0;

/// The nearest to the avatar a rabbit is found, in meters. Same value as `FOUND_NEAREST`.
const FOUND_NEAREST: f64 = 24.0;

/// How much further off a rabbit may be found, in meters. Same value as `FOUND_RANGE`.
const FOUND_RANGE: f64 = 22.0;

/// How willing rabbits must be to be out, 0–1, before any is seen. Same value as
/// `OUT_FROM`.
const OUT_FROM: f64 = 0.3;

/// How long one dash of a frightened rabbit lasts, in seconds. It runs the whole dash the
/// way it set off; one that finds the avatar still near when the dash is run sets off
/// again, away from where the avatar is by then. Same value as `FRIGHT`.
const FRIGHT: f64 = 1.6;

/// A draw from 0 to 1 is centred on zero by taking this away. Same value as the `0.5`s
/// in `stepRabbit`.
const HALF: f64 = 0.5;

/// A rabbit sets off straight away from the avatar, give or take half of this, in
/// radians. The way is drawn once, as the dash begins. Same value as `BOLT_SPREAD`.
const BOLT_SPREAD: f64 = 0.5;

/// How fast a rabbit bolts, in meters per second. Same value as `BOLT`.
const BOLT: f64 = 7.0;

/// How fast a rabbit shuffles, in meters per second. Same value as `SHUFFLE`.
const SHUFFLE: f64 = 1.1;

/// The least a rabbit nibbles between shuffles, in seconds. Same value as `NIBBLE`.
const NIBBLE: f64 = 3.0;

/// How much longer it may nibble, in seconds. Same value as `NIBBLE_RANGE`.
const NIBBLE_RANGE: f64 = 6.0;

/// Before a shuffle a rabbit turns by up to half of this either way, in radians. Same
/// value as `SHUFFLE_TURN`.
const SHUFFLE_TURN: f64 = 2.0;

/// A rabbit shuffles for the last this many seconds of its nibbling. Same value as
/// `SHUFFLING`.
const SHUFFLING: f64 = 0.6;

/// A rabbit that meets ground it cannot cross turns this far, in radians, and tries
/// again. Same value as `BALK`.
const BALK: f64 = 1.3;

/// A rabbit going faster than this, in meters per second, is running, not shuffling.
/// Same value as `RUNNING_FROM`.
const RUNNING_FROM: f64 = 3.0;

/// How fast the hops come at a run, in radians per second. Same value as `RUN_HOPS`.
const RUN_HOPS: f64 = 11.0;

/// How fast the hops come at a shuffle, in radians per second. Same value as
/// `SHUFFLE_HOPS`.
const SHUFFLE_HOPS: f64 = 7.0;

/// How high a hop is at a run, in meters. Same value as `RUN_LEAP`.
const RUN_LEAP: f64 = 0.28;

/// How high a hop is at a shuffle, in meters. Same value as `SHUFFLE_LEAP`.
const SHUFFLE_LEAP: f64 = 0.07;

/// How far a rabbit tips nose-up for each meter it is off the ground, in radians. Same
/// value as `TILT`.
const TILT: f64 = 1.2;

/// The ears flat along the back at a run, in radians. Same value as `EARS_FLAT`.
const EARS_FLAT: f64 = -1.2;

/// The ears standing up to listen at rest, in radians. Same value as `EARS_UP`.
const EARS_UP: f64 = -0.25;

/// How far the ears twitch each way at rest, in radians. Same value as `EAR_TWITCH`.
const EAR_TWITCH: f64 = 0.08;

/// How fast the ears twitch, in radians for each second of nibbling. Same value as
/// `EAR_PACE`.
const EAR_PACE: f64 = 2.0;

/// Rabbits a meter apart, east to west, twitch their ears this far out of step, in
/// radians, so that no two twitch together. `wave_number_fitting` fits it to the map, so
/// that a rabbit's ears keep their rhythm whichever copy of the map it is in. Same value
/// as `EARS_APART`.
const EARS_APART: f64 = 1.0;

/// The copy of a rabbit's place along one axis nearest the avatar, all in meters, `map`
/// being how far the map runs along it before it wraps: its own place unless the avatar
/// is more than half a map off, and its own place where the avatar's is not a finite
/// number, which is near nothing. Mirrors `carried`.
fn carried(place: f64, avatar: f64, map: f64) -> f64 {
  let copy = nearest_copy(place, avatar, map);

  if copy.is_finite() { copy } else { place }
}

/// One rabbit: where it is, what it is doing and how it shows. `Rabbit` in
/// rabbit-warren.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rabbit {
  /// Where it is, in meters east.
  pub x: f64,
  /// Where it is, in meters south.
  pub z: f64,
  /// True once it has ground of its own.
  pub placed: bool,
  /// Which way it faces, in radians: 0 is south.
  pub turn: f64,
  /// How much longer it runs from a fright, in seconds.
  pub fear: f64,
  /// How far through its hopping it is, in radians.
  pub hop: f64,
  /// How much longer it nibbles before its next shuffle, in seconds.
  pub rest: f64,
  /// True for a hare of the snows, whose coat is `WINTER_COAT`.
  pub white: bool,
  /// True while it is out to be seen.
  pub visible: bool,
  /// Its height, in meters, as last shown.
  pub y: f64,
  /// How far off the ground its hop has it, in meters.
  pub leap: f64,
  /// How far it is tipped nose-up, in radians, below zero.
  pub tilt: f64,
  /// How its ears are laid, in radians.
  pub ears: f64,
}

impl Rabbit {
  /// The rabbit before it has been found ground. `index` is which rabbit of the warren
  /// it is, from 0: each starts its nibbling a second later than the last, so they do
  /// not all shuffle together. Mirrors `newRabbit`.
  #[must_use]
  pub fn new(index: f64) -> Self {
    Self {
      x: 0.0,
      z: 0.0,
      placed: false,
      turn: 0.0,
      fear: 0.0,
      hop: 0.0,
      rest: index,
      white: false,
      visible: false,
      y: 0.0,
      leap: 0.0,
      tilt: 0.0,
      ears: EARS_UP,
    }
  }

  /// Looks for ground for a rabbit that has none, or has been left behind: a little way
  /// off, where it won't be seen to appear. It stays out of sight this frame either way.
  fn find_ground<Blocked: Fn(f64, f64) -> bool>(
    &mut self,
    [x, z]: [f64; 2],
    land: &RabbitLand<'_, Blocked>,
    random: &mut impl FnMut() -> f64,
  ) {
    let bearing = random() * PI * HALF_TURNS;
    let reach = FOUND_NEAREST + random() * FOUND_RANGE;
    let px = x + sin(bearing) * reach;
    let pz = z + cos(bearing) * reach;

    self.placed = land.homely(px, pz);

    if self.placed {
      self.x = px;
      self.z = pz;
      self.turn = random() * PI * HALF_TURNS;
      self.fear = 0.0;
      self.white = land.white(px, pz);
    }

    self.visible = false;
  }

  /// Moves the rabbit on by a frame of `length` seconds, taken as `frame_length` has it.
  /// Mirrors `stepRabbit`.
  ///
  /// A rabbit sits and nibbles, shuffling a step now and then. Come too close and it
  /// bolts in long hops away, a dash at a time, each dash straight, and sits up again
  /// once a dash ends with nobody near. `avatar` is the avatar's place, in meters east
  /// and south, wrapped or not; `out` is how willing rabbits are to be out, 0–1; `random`
  /// is a source of numbers from 0 up to but not 1.
  pub fn step<Blocked: Fn(f64, f64) -> bool>(
    &mut self,
    length: f64,
    avatar: [f64; 2],
    out: f64,
    land: &RabbitLand<'_, Blocked>,
    random: &mut impl FnMut() -> f64,
  ) {
    let dt = frame_length(length);

    // The avatar may be given a whole map from where it last was: the same place. The
    // rabbit is then at the copy of its own place nearest the avatar, not lost.
    self.x = carried(self.x, avatar[0], land.width());
    self.z = carried(self.z, avatar[1], land.depth());

    let dx = self.x - avatar[0];
    let dz = self.z - avatar[1];
    let away = hypot(dx, dz);

    if !self.placed || away > LOST {
      self.find_ground(avatar, land, random);

      return;
    }

    self.visible = out > OUT_FROM;

    if !self.visible {
      return;
    }

    // A dash is run the way it was begun: only a rabbit not already running draws a way.
    // Written as JavaScript's `!(fear > 0)`, which a fear that is not a number passes.
    if away < NERVE && (self.fear <= 0.0 || self.fear.is_nan()) {
      self.fear = FRIGHT;
      self.turn = facing(dx, dz) + (random() - HALF) * BOLT_SPREAD;
    }

    let speed = if self.fear > 0.0 {
      self.fear -= dt;

      BOLT
    } else {
      // Nibbling: mostly still, with a short shuffle to a new patch now and then.
      self.rest -= dt;

      if self.rest < 0.0 {
        self.rest = NIBBLE + random() * NIBBLE_RANGE;
        self.turn += (random() - HALF) * SHUFFLE_TURN;
      }

      if self.rest < SHUFFLING { SHUFFLE } else { 0.0 }
    };
    let running = speed > RUNNING_FROM;

    if speed > 0.0 {
      let nx = self.x + sin(self.turn) * speed * dt;
      let nz = self.z + cos(self.turn) * speed * dt;

      if land.homely(nx, nz) {
        self.x = nx;
        self.z = nz;
        self.hop += dt * if running { RUN_HOPS } else { SHUFFLE_HOPS };
      } else {
        self.turn += BALK;
      }
    } else {
      self.hop = 0.0;
    }

    self.leap = sin(self.hop).abs() * if running { RUN_LEAP } else { SHUFFLE_LEAP };
    self.y = land.height(self.x, self.z) + self.leap;
    self.tilt = -self.leap * TILT;
    // Ears go flat along the back at a run and stand up to listen at rest.
    self.ears = if running {
      EARS_FLAT
    } else {
      EARS_UP
        + sin(self.rest * EAR_PACE + self.x * wave_number_fitting(EARS_APART, land.width()))
          * EAR_TWITCH
    };
  }
}
