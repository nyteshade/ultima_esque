//! The bats and rats of a dungeon level. Mirrors
//! `renderer/interiors/dungeon/vermin-run.js`.

use crate::frame_step::frame_length;
use world::js_number::{atan2, cos, sin, to_int32, to_uint32};
use world::rng::Mulberry32;

/// The share of chambers that have bats. Same value as `BAT_DENS` in vermin-run.js.
const BAT_DENS: f64 = 0.6;

/// The share of chambers that have a rat. Same value as `RAT_DENS`.
const RAT_DENS: f64 = 0.7;

/// How fast a rat runs, in meters per second. Same value as `RAT_PACE`.
const RAT_PACE: f64 = 2.2;

/// How fast a bat's wings beat, in radians a second. Same value as `WINGBEAT`.
const WINGBEAT: f64 = 19.0;

/// How far a bat's wings swing, in radians. Same value as `WING_SWING`.
const WING_SWING: f64 = 0.9;

/// The fewest bats in a chamber that has them and how many counts there are from there
/// up; the narrowest circle a bat flies and how much wider the widest is, in meters;
/// the lowest it flies and how much higher the highest, in meters; the slowest it
/// circles, in radians a second (the fastest is one more); and the farthest round the
/// circle it starts, in radians. Same values as in `createVerminRun`.
const BATS_LEAST: i32 = 2;
/// See [`BATS_LEAST`].
const BAT_COUNTS: f64 = 3.0;
/// See [`BATS_LEAST`].
const LANE_LEAST: f64 = 1.2;
/// See [`BATS_LEAST`].
const LANE_RANGE: f64 = 2.4;
/// See [`BATS_LEAST`].
const HEIGHT_LEAST: f64 = 2.6;
/// See [`BATS_LEAST`].
const HEIGHT_RANGE: f64 = 1.2;
/// See [`BATS_LEAST`].
const BAT_PACE_LEAST: f64 = 1.4;
/// See [`BATS_LEAST`].
const START_RANGE: f64 = 6.0;

/// How many times round its circle a bat bobs, and how far, in meters. Same values as
/// in `createVerminRun`.
const BOBS: f64 = 2.3;
/// See [`BOBS`].
const BOB: f64 = 0.3;

/// The longest a rat first sits, in seconds; the chance each second that a running rat
/// turns of its own accord; how far to either side of the way home it may turn, across,
/// in radians; the chance it then sits, the shortest it sits and how much longer the
/// longest, in seconds. Same values as in `createVerminRun`.
const RAT_FIRST_REST: f64 = 3.0;
/// See [`RAT_FIRST_REST`].
const RAT_TURNS_PER_SECOND: f64 = 0.4;
/// See [`RAT_FIRST_REST`].
const RAT_TURN_SPREAD: f64 = 2.4;
/// See [`RAT_FIRST_REST`].
const RAT_SITS: f64 = 0.5;
/// See [`RAT_FIRST_REST`].
const RAT_REST_LEAST: f64 = 0.4;
/// See [`RAT_FIRST_REST`].
const RAT_REST_RANGE: f64 = 2.0;

/// A bat circling under the roof of its chamber. Mirrors the `Bat` typedef in
/// vermin-run.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bat {
  /// The middle of its chamber, as `(x, z)` in meters.
  pub den: (f64, f64),
  /// How wide a circle it flies, in meters.
  pub lane: f64,
  /// How high it flies, in meters.
  pub height: f64,
  /// How fast it circles, in radians a second.
  pub pace: f64,
  /// Where on the circle it started, in radians.
  pub at: f64,
  /// Where it is, as `[x, y, z]` in meters.
  pub position: [f64; 3],
  /// Which way it faces, in radians about the vertical axis.
  pub turn: f64,
  /// How far its right wing is raised, in radians; the left is the same the other way.
  pub flap: f64,
}

/// A rat that scurries along the floor and stops to sniff. Mirrors the `Rat` typedef in
/// vermin-run.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rat {
  /// The middle of its chamber, as `(x, z)` in meters.
  pub den: (f64, f64),
  /// Where it is along x, in meters.
  pub x: f64,
  /// Where it is along z, in meters.
  pub z: f64,
  /// Which way it faces, in radians about the vertical axis.
  pub turn: f64,
  /// How long it still sits where it is, in seconds.
  pub rest: f64,
}

/// The small things that live in a dungeon level. Mirrors `createVerminRun`.
#[derive(Debug, Clone, PartialEq)]
pub struct VerminRun {
  /// The bats, chamber by chamber.
  bats: Vec<Bat>,
  /// The rats, one to a chamber that has one.
  rats: Vec<Rat>,
  /// Time as the frames have counted it, in seconds.
  seconds: f64,
}

impl VerminRun {
  /// Fills a level. `dens` are the middles of its chambers, as `(x, z)` in meters, and
  /// `seed` the level's seed for them (`LevelPlan::vermin_seed`).
  pub fn new(dens: &[(f64, f64)], seed: f64) -> Self {
    let mut rng = Mulberry32::new(to_uint32(seed));
    // Which chambers have bats is drawn for every chamber before any bat is.
    let roosts: Vec<(f64, f64)> = dens
      .iter()
      .copied()
      .filter(|_| rng.next_f64() < BAT_DENS)
      .collect();
    let mut bats = Vec::new();

    for den in roosts {
      let colony = BATS_LEAST + to_int32((rng.next_f64() * BAT_COUNTS).floor());

      for _ in 0..colony {
        let lane = LANE_LEAST + rng.next_f64() * LANE_RANGE;
        let height = HEIGHT_LEAST + rng.next_f64() * HEIGHT_RANGE;
        let pace = BAT_PACE_LEAST + rng.next_f64();
        let at = rng.next_f64() * START_RANGE;

        bats.push(Bat {
          den,
          lane,
          height,
          pace,
          at,
          position: [den.0, 0.0, den.1],
          turn: 0.0,
          flap: 0.0,
        });
      }
    }

    let nests: Vec<(f64, f64)> = dens
      .iter()
      .copied()
      .filter(|_| rng.next_f64() < RAT_DENS)
      .collect();
    let rats = nests
      .into_iter()
      .map(|den| {
        let turn = rng.next_f64() * START_RANGE;
        let rest = rng.next_f64() * RAT_FIRST_REST;

        Rat {
          den,
          x: den.0,
          z: den.1,
          turn,
          rest,
        }
      })
      .collect();

    Self {
      bats,
      rats,
      seconds: 0.0,
    }
  }

  /// The bats as they are now.
  pub fn bats(&self) -> &[Bat] {
    &self.bats
  }

  /// The rats as they are now.
  pub fn rats(&self) -> &[Rat] {
    &self.rats
  }

  /// Lets a frame that lasted `lasted` seconds pass, taken as [`frame_length`] takes
  /// it. `blocked` is true where nothing can go, and `random` gives a number from 0 up to 1 each time it is called: what decides when a
  /// rat turns and how long it sits.
  pub fn update(
    &mut self,
    lasted: f64,
    blocked: impl Fn(f64, f64) -> bool,
    random: &mut impl FnMut() -> f64,
  ) {
    let dt = frame_length(lasted);

    self.seconds += dt;

    for bat in &mut self.bats {
      let angle = bat.at + self.seconds * bat.pace;

      bat.position = [
        bat.den.0 + cos(angle) * bat.lane,
        bat.height + sin(angle * BOBS) * BOB,
        bat.den.1 + sin(angle) * bat.lane,
      ];
      bat.turn = -angle;
      bat.flap = sin(self.seconds * WINGBEAT + bat.at) * WING_SWING;
    }

    for rat in &mut self.rats {
      if rat.rest > 0.0 {
        rat.rest -= dt;

        continue;
      }

      let x = rat.x + sin(rat.turn) * RAT_PACE * dt;
      let z = rat.z + cos(rat.turn) * RAT_PACE * dt;

      if blocked(x, z) || random() < dt * RAT_TURNS_PER_SECOND {
        rat.turn = atan2(rat.den.0 - rat.x, rat.den.1 - rat.z) + (random() - 0.5) * RAT_TURN_SPREAD;
        rat.rest = if random() < RAT_SITS {
          RAT_REST_LEAST + random() * RAT_REST_RANGE
        } else {
          0.0
        };
      } else {
        rat.x = x;
        rat.z = z;
      }
    }
  }
}
