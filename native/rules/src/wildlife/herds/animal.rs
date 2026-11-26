//! One grazing animal of a herd and the frame it lives through.

use std::f64::consts::PI;

use world::js_number::{cos, hypot, max, min, sin};
use world::{Manifest, WorldSampler};

use crate::dry_ground::is_dry_ground;
use crate::facing::facing;
use crate::frame_step::frame_length;
use crate::wildlife::grazer_neck;

/// How far a herd strays from its home, in meters. Same value as `ROAM` in herd-range.js.
pub(super) const ROAM: f64 = 22.0;

/// Ground this blocked or more, 0–1, is no home for a herd and no way for an animal.
/// Same value as `BLOCKED_FROM`.
pub(super) const BLOCKED_FROM: f64 = 0.5;

/// A whole turn is this many half turns. Same value as the `2` in `Math.PI * 2`.
pub(super) const HALF_TURNS: f64 = 2.0;

/// How close the avatar may come before an animal bolts, in meters. Same value as `SHY`.
const SHY: f64 = 9.0;

/// How far an animal's body sinks when it lies down, in meters. Same value as
/// `LYING_DROP`.
const LYING_DROP: f64 = 0.5;

/// An animal this close to the avatar, in meters, is on top of it and has no way to
/// bolt. Same value as `TOO_CLOSE`.
const TOO_CLOSE: f64 = 0.01;

/// A startled animal runs this many times [`SHY`] away. Same value as `BOLT_REACH`.
const BOLT_REACH: f64 = 1.8;

/// How long a startled animal stays alarmed, in seconds. Same value as `ALARM`.
const ALARM: f64 = 2.5;

/// Below this much daylight, 0–1, the herd beds down. Same value as `BEDTIME`.
const BEDTIME: f64 = 0.25;

/// An animal takes a second to lie down and gets up this many times as fast. Same value
/// as `RISING`.
const RISING: f64 = 2.5;

/// An animal within this of where it is going, in meters, has arrived. Same value as
/// `ARRIVED`.
const ARRIVED: f64 = 0.5;

/// How fast an animal bolts, in meters per second. Same value as `BOLT`.
const BOLT: f64 = 5.2;

/// How fast an animal ambles, in meters per second. Same value as `AMBLE`.
const AMBLE: f64 = 0.9;

/// An animal that meets water or a wall waits this long, in seconds, then picks again.
/// Same value as `BALKED`.
const BALKED: f64 = 0.01;

/// How fast the stride runs at a bolt, in radians per second. Same value as
/// `BOLT_STRIDE`.
const BOLT_STRIDE: f64 = 13.0;

/// How fast the stride runs at an amble, in radians per second. Same value as
/// `AMBLE_STRIDE`.
const AMBLE_STRIDE: f64 = 5.0;

/// The least an animal that has grazed its fill rests, in seconds. Same value as
/// `SHORTEST_REST`.
const SHORTEST_REST: f64 = 4.0;

/// How much longer it may rest, in seconds. Same value as `REST_RANGE`.
const REST_RANGE: f64 = 14.0;

/// One grazing animal of a herd: `Animal` in herd-range.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Animal {
  /// How large it is, as a share of a cow.
  pub size: f64,
  /// Where it is, in meters east.
  pub x: f64,
  /// Where it is, in meters south.
  pub z: f64,
  /// Where it is going, in meters east.
  pub goal_x: f64,
  /// Where it is going, in meters south.
  pub goal_z: f64,
  /// How much longer it grazes where it is, in seconds.
  pub rest: f64,
  /// How far through its stride it is, in radians.
  pub stride: f64,
  /// The herd's home, in meters east.
  pub home_x: f64,
  /// The herd's home, in meters south.
  pub home_z: f64,
  /// How much longer it is alarmed, in seconds.
  pub alarm: f64,
  /// How far it has lain down, 0–1.
  pub down: f64,
  /// Which way it faces, in radians: 0 is south.
  pub heading: f64,
  /// How far its neck is lowered, in radians.
  pub neck: f64,
  /// True while it is walking.
  pub walking: bool,
  /// Its height, in meters, as last shown.
  pub y: f64,
}

impl Animal {
  /// Takes a step toward where the animal is going, if the ground there will bear it:
  /// dry, and not blocked. One that meets water or a wall waits a moment and picks again.
  fn walk(
    &mut self,
    dt: f64,
    [dx, dz, far]: [f64; 3],
    sampler: &WorldSampler<'_>,
    manifest: &Manifest,
  ) {
    let tile = manifest.tile_size_meters;
    let pace = if self.alarm > 0.0 { BOLT } else { AMBLE };
    let nx = self.x + dx / far * pace * dt;
    let nz = self.z + dz / far * pace * dt;
    // Dry is measured from the sea's own level, and clear of all the sea is ever drawn at.
    let dry = is_dry_ground(
      sampler.height_at(nx / tile, nz / tile),
      manifest.sea_level,
      tile,
    );

    if dry && sampler.blocked_at(nx / tile, nz / tile) < BLOCKED_FROM {
      self.x = nx;
      self.z = nz;
      self.heading = facing(dx, dz);
    } else {
      self.rest = BALKED;
    }

    self.stride += dt
      * if self.alarm > 0.0 {
        BOLT_STRIDE
      } else {
        AMBLE_STRIDE
      };
  }

  /// Carries the animal east and south, in meters, with everything it knows: where it is,
  /// where it is going and where its herd's home is. Mirrors `carryAnimal`.
  pub fn carry(&mut self, east: f64, south: f64) {
    self.x += east;
    self.goal_x += east;
    self.home_x += east;
    self.z += south;
    self.goal_z += south;
    self.home_z += south;
  }

  /// Moves the animal on by a frame of `length` seconds, taken as `frame_length` has it.
  /// Mirrors `stepAnimal`.
  ///
  /// Each animal wanders near the herd's home, stops to graze with its head down, and
  /// walks on. One that finds the avatar close bolts directly away and settles again
  /// once it has put some ground between them. At night the herd beds down where it
  /// stands, and only a fright gets it up. `avatar` is the avatar's place, in meters east
  /// and south; `day` is how much daylight there is, 0–1; `manifest` gives the side of a
  /// tile and the height of mean sea level; `random` is a source of numbers from 0 up to
  /// but not 1.
  pub fn step(
    &mut self,
    length: f64,
    avatar: [f64; 2],
    day: f64,
    sampler: &WorldSampler<'_>,
    manifest: &Manifest,
    random: &mut impl FnMut() -> f64,
  ) {
    let tile = manifest.tile_size_meters;
    let dt = frame_length(length);
    let to_x = avatar[0] - self.x;
    let to_z = avatar[1] - self.z;
    let close = hypot(to_x, to_z);

    if close < SHY && close > TOO_CLOSE {
      self.goal_x = self.x - to_x / close * SHY * BOLT_REACH;
      self.goal_z = self.z - to_z / close * SHY * BOLT_REACH;
      self.rest = 0.0;
      self.alarm = ALARM;
    }

    self.alarm = max(0.0, self.alarm - dt);

    let dx = self.goal_x - self.x;
    let dz = self.goal_z - self.z;
    let far = hypot(dx, dz);
    // At night the herd beds down where it stands, and only a fright gets it up.
    let bedded = day < BEDTIME && self.alarm <= 0.0;

    self.down = min(
      1.0,
      max(0.0, self.down + if bedded { dt } else { -dt * RISING }),
    );

    let walking = self.rest <= 0.0 && far > ARRIVED && self.down <= 0.0;

    if walking {
      self.walk(dt, [dx, dz, far], sampler, manifest);
    } else if self.rest > 0.0 {
      self.rest -= dt;
    } else {
      let turn = random() * PI * HALF_TURNS;

      self.goal_x = self.home_x + cos(turn) * random() * ROAM;
      self.goal_z = self.home_z + sin(turn) * random() * ROAM;
      self.rest = SHORTEST_REST + random() * REST_RANGE;
    }

    self.walking = walking;
    self.y = sampler.height_at(self.x / tile, self.z / tile) * tile - LYING_DROP * self.down;
    self.neck = grazer_neck(self.neck, walking, self.down, dt);
  }
}
