//! The breath that shows in cold air: when a puff is breathed out, how it drifts, swells
//! and thins away. Mirrors `renderer/breath-puffs.js`, which `renderer/breath.js` draws.

use world::js_number::{cos, max, min, sin};
use world::wrap::nearest_copy;

use crate::frame_step::frame_length;

/// Most puffs of breath in the air at once. Same value as `PUFF_COUNT` in
/// breath-puffs.js.
pub const PUFF_COUNT: usize = 8;

/// How long a puff hangs before it has thinned to nothing, in seconds. Same value as
/// `PUFF_LIFE`.
pub const PUFF_LIFE: f64 = 1.8;

/// Colour of a puff, as red, green and blue bytes. Same value as `PUFF_COLOR`
/// (`#f2f6fa`).
pub const PUFF_COLOR: [u8; 3] = [0xf2, 0xf6, 0xfa];

/// How rough a puff is to light, 0–1. Same value as `PUFF_ROUGHNESS`.
pub const PUFF_ROUGHNESS: f64 = 1.0;

/// How much of what is behind it a puff hides, 0–1. Same value as `PUFF_OPACITY`.
pub const PUFF_OPACITY: f64 = 0.22;

/// Breaths out in a second by someone standing still. Same value as `BREATHS_AT_REST`.
const BREATHS_AT_REST: f64 = 0.35;

/// How many more breaths a second at a full run. Same value as `BREATHS_WITH_EFFORT`.
const BREATHS_WITH_EFFORT: f64 = 0.9;

/// A full breath: what the lungs hold after breathing out, counted down to nothing by
/// the breaths per second. Same value as the `lungs = 1` in `createBreathPuffs`.
const FULL_LUNGS: f64 = 1.0;

/// How far in front of the head a puff starts, in meters. Same value as `AHEAD_OF_FACE`.
const AHEAD_OF_FACE: f64 = 0.22;

/// How far below the mouth a puff starts, in meters. Same value as `BELOW_MOUTH`.
const BELOW_MOUTH: f64 = 0.06;

/// How fast a puff leaves the mouth, the way the body faces, in meters per second. Same
/// value as `BLOWN`.
const BLOWN: f64 = 0.35;

/// How fast a puff rises, in meters per second. Same value as `RISE`.
const RISE: f64 = 0.18;

/// The share of its speed forward a puff loses in a second. Same value as `SLOWING`.
const SLOWING: f64 = 1.5;

/// A puff's radius as it leaves the mouth, in meters. Same value as `FIRST_RADIUS`.
const FIRST_RADIUS: f64 = 0.05;

/// How much radius a puff would gain over its life, in meters. Same value as `SWELL`.
const SWELL: f64 = 0.2;

/// One puff: where it is, how fast it still drifts and how long ago it was breathed out.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Puff {
  /// Where it is, in meters east.
  x: f64,
  /// Its height, in meters.
  y: f64,
  /// Where it is, in meters south.
  z: f64,
  /// How long ago it was breathed out, in seconds; [`PUFF_LIFE`] or more once spent.
  age: f64,
  /// How fast it drifts east, in meters per second.
  vx: f64,
  /// How fast it drifts south, in meters per second.
  vz: f64,
}

/// One puff as it shows after a frame: `ShownPuff` in breath-puffs.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShownPuff {
  /// Where the puff is, in meters east.
  pub x: f64,
  /// Its height, in meters.
  pub y: f64,
  /// Where it is, in meters south.
  pub z: f64,
  /// Its radius, in meters: 0 for one that has thinned away.
  pub radius: f64,
}

/// One frame of the breather: where the mouth is and what the air and the body are doing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Breather {
  /// Where the mouth is, in meters east, up and south.
  pub mouth: [f64; 3],
  /// Which way the body faces, in radians: 0 is south, a quarter turn is east.
  pub turn: f64,
  /// Whether the air is cold enough to show breath.
  pub cold: bool,
  /// How hard the body is working, 0–1.
  pub effort: f64,
}

/// How large a puff is that has had `done` of its life, 0–1: its radius, in meters. It
/// swells as it leaves and thins to nothing. Mirrors `puffRadius`.
#[must_use]
pub fn puff_radius(done: f64) -> f64 {
  (FIRST_RADIUS + SWELL * done) * (1.0 - done * done)
}

/// The breath that shows in cold air: `createBreathPuffs` in breath-puffs.js. A small
/// white puff in front of the face at every breath out, which swells, rises a little and
/// is gone; working hard makes the breaths come faster.
#[derive(Debug, Clone, PartialEq)]
pub struct BreathPuffs {
  /// How far the map runs before it repeats, east and south, in meters.
  map_meters: [f64; 2],
  /// Every puff, in the air or spent.
  puffs: [Puff; PUFF_COUNT],
  /// Which puff the next breath takes the place of.
  next: usize,
  /// How much breath is left before the next one out, from [`FULL_LUNGS`] down.
  lungs: f64,
}

impl BreathPuffs {
  /// No breath in the air yet, and a full breath to let out. `map_meters` is how far the
  /// map runs before it repeats, east and south, in meters.
  #[must_use]
  pub fn new(map_meters: [f64; 2]) -> Self {
    Self {
      map_meters,
      puffs: [Puff {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        age: PUFF_LIFE,
        vx: 0.0,
        vz: 0.0,
      }; PUFF_COUNT],
      next: 0,
      lungs: FULL_LUNGS,
    }
  }

  /// Moves the breath on by a frame of `length` seconds, taken as
  /// [`frame_length`](crate::frame_step::frame_length) takes it, and gives every one of the
  /// [`PUFF_COUNT`], in a fixed order, as it now shows, each at its copy nearest the mouth,
  /// which may be handed over wrapped.
  pub fn step(&mut self, length: f64, breather: &Breather) -> [ShownPuff; PUFF_COUNT] {
    let dt = frame_length(length);
    let [x, y, z] = breather.mouth;
    let [map_width, map_depth] = self.map_meters;
    let breathed = dt * (BREATHS_AT_REST + BREATHS_WITH_EFFORT * breather.effort);

    // Only breath that is a finite amount, and breathed out, empties the lungs: anything
    // else added in would stay there for good.
    if breathed > 0.0 && breathed.is_finite() {
      self.lungs -= breathed;
    }

    // In warm air a breath that is due is held ready, so the first cold frame shows one.
    if self.lungs <= 0.0 && !breather.cold {
      self.lungs = 0.0;
    } else if self.lungs <= 0.0 {
      if let Some(puff) = self.puffs.get_mut(self.next) {
        puff.x = x + sin(breather.turn) * AHEAD_OF_FACE;
        puff.y = y - BELOW_MOUTH;
        puff.z = z + cos(breather.turn) * AHEAD_OF_FACE;
        puff.vx = sin(breather.turn) * BLOWN;
        puff.vz = cos(breather.turn) * BLOWN;
        puff.age = 0.0;
      }

      // The next breath is due one breath after this one was due, not after the frame
      // that found it, so breaths come evenly whatever the frame's length. One puff
      // leaves a frame: what is overdue by more than that is let go.
      self.next = (self.next + 1) % PUFF_COUNT;
      self.lungs = max(0.0, self.lungs + FULL_LUNGS);
    }

    self.puffs.each_mut().map(|puff| {
      let alive = puff.age < PUFF_LIFE;

      if alive {
        // The most a puff can lose of its speed is all of it: it stops, and is never
        // sent back toward the mouth.
        let kept = max(0.0, 1.0 - dt * SLOWING);

        puff.age += dt;
        puff.x = nearest_copy(puff.x, x, map_width) + puff.vx * dt;
        puff.z = nearest_copy(puff.z, z, map_depth) + puff.vz * dt;
        puff.y += RISE * dt;
        puff.vx *= kept;
        puff.vz *= kept;
      }

      ShownPuff {
        x: puff.x,
        y: puff.y,
        z: puff.z,
        radius: if alive {
          puff_radius(min(1.0, puff.age / PUFF_LIFE))
        } else {
          0.0
        },
      }
    })
  }
}
