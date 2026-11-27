//! The bats that hunt overhead at dusk: when they are out and how each flits round the
//! avatar. Mirrors `renderer/wildlife/bat-colony.js`, which `bats.js` draws.

use world::js_number::{cos, sin};

use crate::facing::{facing, step_across};
use crate::frame_step::frame_length;

/// How many bats hunt round the avatar. Same value as `BAT_COUNT` in bat-colony.js.
pub const BAT_COUNT: usize = 6;

/// Colour of a bat, as red, green and blue bytes. Same value as `BAT_COLOR` (`#17141a`).
pub const BAT_COLOR: [u8; 3] = [0x17, 0x14, 0x1a];

/// How much the bats must be out, 0–1, before any is seen. Same value as `OUT_FROM`.
const OUT_FROM: f64 = 0.2;

/// Each bat starts this much further round its rhythm than the one before, in seconds.
/// Same value as `PHASE_APART`.
const PHASE_APART: f64 = 2.1;

/// Each bat starts this much further round its circle than the one before, in radians.
/// Same value as `TURN_APART`.
const TURN_APART: f64 = 1.0;

/// The radius of the first bat's circle, in meters. Same value as `NEAREST_CIRCLE`.
const NEAREST_CIRCLE: f64 = 5.0;

/// How much wider each next bat's circle is, in meters. Same value as `CIRCLE_APART`.
const CIRCLE_APART: f64 = 1.7;

/// How fast a bat goes round, in radians per second: the steady part. Same value as
/// `TURNING`.
const TURNING: f64 = 1.6;

/// The part of a bat's turning that comes and goes, in radians per second. Same value as
/// `TURNING_SWING`.
const TURNING_SWING: f64 = 1.4;

/// How fast that part comes and goes, in radians per second of the bat's own time. Same
/// value as `TURNING_RHYTHM`.
const TURNING_RHYTHM: f64 = 1.3;

/// How far out a bat flies, as a share of its circle: the steady part. Same value as
/// `REACH`.
const REACH: f64 = 0.7;

/// The share of its circle by which a bat's reach comes and goes. Same value as
/// `REACH_SWING`.
const REACH_SWING: f64 = 0.3;

/// How fast the reach comes and goes, in radians per second. Same value as
/// `REACH_RHYTHM`.
const REACH_RHYTHM: f64 = 0.7;

/// How high a bat flies above the point it hunts round, in meters, before the rest. Same
/// value as `OVERHEAD`.
const OVERHEAD: f64 = 1.3;

/// How much higher a bat flies for each meter of its circle, in meters. Same value as
/// `HIGHER`.
const HIGHER: f64 = 0.14;

/// How far a bat dips and climbs, in meters. Same value as `DIP`.
const DIP: f64 = 0.9;

/// How fast a bat dips and climbs, in radians per second. Same value as `DIP_RHYTHM`.
const DIP_RHYTHM: f64 = 2.3;

/// How fast the wings beat, in radians per second. Same value as `WINGBEAT`.
const WINGBEAT: f64 = 26.0;

/// How far the wings swing, in radians. Same value as `WING_SWING`.
const WING_SWING: f64 = 0.9;

/// One bat as it shows after a frame: `ShownBat` in bat-colony.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShownBat {
  /// True while the bat is out.
  pub visible: bool,
  /// Where it is, in meters east.
  pub x: f64,
  /// Its height, in meters.
  pub y: f64,
  /// Where it is, in meters south.
  pub z: f64,
  /// Which way it faces, in radians: 0 is south.
  pub heading: f64,
  /// How far its wings are raised, in radians: one wing is turned by this and the other
  /// by its opposite.
  pub wing: f64,
}

/// One bat: where it is in its rhythms, and how it last showed.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bat {
  /// The bat's own time, in seconds: it runs only while the bat is out.
  phase: f64,
  /// How far round its circle the bat is, in radians.
  turn: f64,
  /// The radius of its circle, in meters.
  radius: f64,
  /// The bat as it last showed. One that is not out stays where it was last seen.
  shown: ShownBat,
}

/// The bats that come out at dusk: `createBatColony` in bat-colony.js. Small dark shapes
/// that flit and jink a few meters overhead.
#[derive(Debug, Clone, PartialEq)]
pub struct BatColony {
  /// Every bat, out or not.
  bats: [Bat; BAT_COUNT],
  /// How far the map runs before it repeats, east and south, in meters.
  map_meters: [f64; 2],
}

impl BatColony {
  /// The colony before any bat has flown: each on its own circle, a little out of step
  /// with the last. `map_meters` is how far the map runs before it
  /// repeats, east and south, in meters.
  #[must_use]
  pub fn new(map_meters: [f64; 2]) -> Self {
    let mut index = 0.0;

    Self {
      map_meters,
      bats: std::array::from_fn(|_| {
        let bat = Bat {
          phase: index * PHASE_APART,
          turn: index * TURN_APART,
          radius: NEAREST_CIRCLE + index * CIRCLE_APART,
          shown: ShownBat {
            visible: false,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            heading: 0.0,
            wing: 0.0,
          },
        };

        index += 1.0;

        bat
      }),
    }
  }

  /// Moves the bats on by a frame of `length` seconds, taken as `frame_length` has it, and gives every one of the
  /// [`BAT_COUNT`], in a fixed order, as it now shows. `around` is the point they hunt
  /// round (the avatar's head), in meters east, up and south; `out` is how much the bats
  /// are out, 0–1: nothing by day, everything in the dark. A bat that is not out stays
  /// where it was last seen.
  pub fn step(&mut self, length: f64, [x, y, z]: [f64; 3], out: f64) -> [ShownBat; BAT_COUNT] {
    let dt = frame_length(length);
    let [width, depth] = self.map_meters;

    self.bats.each_mut().map(|bat| {
      bat.shown.visible = out > OUT_FROM;

      if !bat.shown.visible {
        return bat.shown;
      }

      bat.phase += dt;
      // A bat never flies straight: its circle tightens and widens and it dips and
      // climbs, each to a rhythm of its own.
      bat.turn += dt * (TURNING + sin(bat.phase * TURNING_RHYTHM) * TURNING_SWING);

      let reach = bat.radius * (REACH + REACH_SWING * sin(bat.phase * REACH_RHYTHM));
      let px = x + sin(bat.turn) * reach;
      let pz = z + cos(bat.turn) * reach;
      let py = y + OVERHEAD + bat.radius * HIGHER + sin(bat.phase * DIP_RHYTHM) * DIP;
      let beat = sin(bat.phase * WINGBEAT);

      bat.shown.heading = facing(
        step_across(px, bat.shown.x, width),
        step_across(pz, bat.shown.z, depth),
      );
      bat.shown.x = px;
      bat.shown.y = py;
      bat.shown.z = pz;
      bat.shown.wing = beat * WING_SWING;

      bat.shown
    })
  }
}
