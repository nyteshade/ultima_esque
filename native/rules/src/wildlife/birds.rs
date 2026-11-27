//! The flock that wheels in the sky: where it circles, where each bird is in it, how many
//! are out and whether they are gulls. Mirrors `renderer/wildlife/bird-flock.js`, which
//! `birds.js` draws.

use world::js_number::{cos, max, min, sin};
use world::rng::Mulberry32;

use crate::facing::{facing, step_across};
use crate::frame_step::frame_length;

/// How many birds fly in the flock. Same value as `FLOCK` in bird-flock.js.
pub const FLOCK: usize = 16;

/// [`FLOCK`] as the number the share of the flock that is out is multiplied by.
const FLOCK_SIZE: f64 = 16.0;

/// Colour of the flock inland, as red, green and blue bytes. Same value as
/// `INLAND_COLOR` (`#2b2a2e`).
pub const INLAND_COLOR: [u8; 3] = [0x2b, 0x2a, 0x2e];

/// Colour of the flock by the sea, where the birds are gulls. Same value as `GULL_COLOR`
/// (`#e4e8ee`).
pub const GULL_COLOR: [u8; 3] = [0xe4, 0xe8, 0xee];

/// Seed of the places the birds keep in the flock. Same value as `SEED`.
const SEED: u32 = 90210;

/// How much of the flock must be flying, 0–1, before it is seen at all. Same value as
/// `OUT_FROM`.
const OUT_FROM: f64 = 0.02;

/// A draw from 0 to 1 is centred on zero by taking this away. Same value as the `0.5`s
/// in `createBirdFlock`.
const HALF: f64 = 0.5;

/// The box the birds' own places fill, in meters across and along. Same value as
/// `FLOCK_WIDTH`.
const FLOCK_WIDTH: f64 = 26.0;

/// The same box, in meters up and down. Same value as `FLOCK_HEIGHT`.
const FLOCK_HEIGHT: f64 = 9.0;

/// How fast the slowest bird's wings beat, in radians per second. Same value as
/// `SLOWEST_BEAT`.
const SLOWEST_BEAT: f64 = 5.0;

/// How much faster the fastest bird's wings beat, in radians per second. Same value as
/// `BEAT_RANGE`.
const BEAT_RANGE: f64 = 3.0;

/// Where in its weave a bird starts, in radians: up to this. Same value as `WEAVE_RANGE`.
const WEAVE_RANGE: f64 = 10.0;

/// The share of the way to the coast's look, or back, the flock goes in a second. Same
/// value as `SHORE_EASE`.
const SHORE_EASE: f64 = 0.4;

/// How fast the flock's middle goes round the camera, in radians per second. Same value
/// as `WHEELING`.
const WHEELING: f64 = 0.11;

/// How far from the camera the flock's middle circles, in meters. Same value as `CIRCLE`.
const CIRCLE: f64 = 70.0;

/// How far the middle strays from that circle, in meters. Same value as `STRAY`.
const STRAY: f64 = 40.0;

/// The pace of the straying east, as a share of the circling's. Same value as
/// `STRAY_PACE_EAST`.
const STRAY_PACE_EAST: f64 = 0.37;

/// The pace of the straying south, as a share of the circling's. Same value as
/// `STRAY_PACE_SOUTH`.
const STRAY_PACE_SOUTH: f64 = 0.29;

/// The flock flies at least this far above the camera, in meters. Same value as
/// `ABOVE_CAMERA`.
const ABOVE_CAMERA: f64 = 14.0;

/// How much nearer the camera gulls fly, in meters. Same value as `GULLS_NEARER`.
const GULLS_NEARER: f64 = 8.0;

/// How high the flock flies over low ground, in meters. Same value as `CEILING`.
const CEILING: f64 = 55.0;

/// How much lower gulls fly, in meters. Same value as `GULLS_LOWER`.
const GULLS_LOWER: f64 = 30.0;

/// How far the flock's height rises and falls, in meters. Same value as `CEILING_SWING`.
const CEILING_SWING: f64 = 16.0;

/// The pace of that rise and fall, as a share of the circling's. Same value as
/// `CEILING_PACE`.
const CEILING_PACE: f64 = 0.8;

/// How fast a bird weaves round its own place, in radians per second. Same value as
/// `WEAVE_PACE`.
const WEAVE_PACE: f64 = 0.35;

/// How far a bird weaves across and along, in meters. Same value as `WEAVE`.
const WEAVE: f64 = 9.0;

/// How far a bird bobs up and down, in meters. Same value as `BOB`.
const BOB: f64 = 2.0;

/// The pace of the bobbing, as a multiple of the weave's. Same value as `BOB_PACE`.
const BOB_PACE: f64 = 1.3;

/// How far a wing swings each way, in radians. Same value as `WING_SWING`.
const WING_SWING: f64 = 0.7;

/// A bird turns to face the way it went only if it moved further than this, squared, in
/// meters. Same value as `MOVED`.
const MOVED: f64 = 1e-8;

/// One bird as it shows after a frame: `ShownBird` in bird-flock.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShownBird {
  /// True while this bird is flying.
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
  pub flap: f64,
}

/// The flock as it shows after a frame: `ShownFlock` in bird-flock.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShownFlock {
  /// True while any of the flock is flying.
  pub visible: bool,
  /// How much the flock is gulls, 0–1: its colour lies this far from [`INLAND_COLOR`] to
  /// [`GULL_COLOR`].
  pub shore: f64,
  /// Every one of the [`FLOCK`], in a fixed order.
  pub birds: [ShownBird; FLOCK],
}

/// One bird's own place in the flock and its own rhythms.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bird {
  /// Its place from the flock's middle, in meters east, up and south.
  slot: [f64; 3],
  /// How fast its wings beat, in radians per second.
  beat: f64,
  /// Where in its weave it starts, in radians.
  weave: f64,
}

/// A flock of birds that wheels in the sky near the camera: `createBirdFlock` in
/// bird-flock.js. The flock circles a point that drifts around the camera, and every bird
/// weaves about its own place in it.
#[derive(Debug, Clone, PartialEq)]
pub struct BirdFlock {
  /// Each bird's place and rhythms, drawn once from [`SEED`].
  birds: [Bird; FLOCK],
  /// The flock as it last showed.
  shown: ShownFlock,
  /// How far round the camera the flock's middle has gone, in radians.
  turn: f64,
  /// Time as the frames have counted it, in seconds.
  seconds: f64,
  /// How far the map runs before it repeats, east and south, in meters.
  map_meters: [f64; 2],
}

impl BirdFlock {
  /// The flock before its first frame: every bird given its place, all at the origin.
  /// `map_meters` is how far the map runs before it
  /// repeats, east and south, in meters.
  #[must_use]
  pub fn new(map_meters: [f64; 2]) -> Self {
    let mut rng = Mulberry32::new(SEED);

    Self {
      map_meters,
      birds: std::array::from_fn(|_| {
        let across = (rng.next_f64() - HALF) * FLOCK_WIDTH;
        let up = (rng.next_f64() - HALF) * FLOCK_HEIGHT;
        let along = (rng.next_f64() - HALF) * FLOCK_WIDTH;
        let beat = SLOWEST_BEAT + rng.next_f64() * BEAT_RANGE;
        let weave = rng.next_f64() * WEAVE_RANGE;

        Bird {
          slot: [across, up, along],
          beat,
          weave,
        }
      }),
      shown: ShownFlock {
        visible: false,
        shore: 0.0,
        birds: [ShownBird {
          visible: false,
          x: 0.0,
          y: 0.0,
          z: 0.0,
          heading: 0.0,
          flap: 0.0,
        }; FLOCK],
      },
      turn: 0.0,
      seconds: 0.0,
    }
  }

  /// Moves the flock on by a frame of `dt` seconds and gives it as it now shows. `camera`
  /// is where the camera is, in meters east, up and south; `out` is how much of the flock
  /// is flying, 0–1; `coast` is 1 by the sea, where the birds are gulls, and 0 inland.
  pub fn step(&mut self, length: f64, [cx, cy, cz]: [f64; 3], out: f64, coast: f64) -> ShownFlock {
    let dt = frame_length(length);

    self.seconds += dt;
    // Inland the flock is dark and high. By the sea it is gulls: pale, and low over the
    // water.
    self.shown.shore += (coast - self.shown.shore) * min(1.0, dt * SHORE_EASE);
    self.turn += dt * WHEELING;
    self.shown.visible = out > OUT_FROM;

    let (turn, seconds, shore) = (self.turn, self.seconds, self.shown.shore);
    let center_x = cx + cos(turn) * CIRCLE + sin(turn * STRAY_PACE_EAST) * STRAY;
    let center_y = max(
      cy + ABOVE_CAMERA - GULLS_NEARER * shore,
      CEILING - GULLS_LOWER * shore + sin(turn * CEILING_PACE) * CEILING_SWING,
    );
    let center_z = cz + sin(turn) * CIRCLE + cos(turn * STRAY_PACE_SOUTH) * STRAY;
    let mut index = 0.0;

    for (bird, shown) in self.birds.iter().zip(&mut self.shown.birds) {
      let spin = seconds * WEAVE_PACE + bird.weave;
      let x = center_x + bird.slot[0] + cos(spin) * WEAVE;
      let y = center_y + bird.slot[1] + sin(spin * BOB_PACE) * BOB;
      let z = center_z + bird.slot[2] + sin(spin) * WEAVE;
      let ahead_x = step_across(x, shown.x, self.map_meters[0]);
      let ahead_y = y - shown.y;
      let ahead_z = step_across(z, shown.z, self.map_meters[1]);

      shown.visible = index < FLOCK_SIZE * out;
      shown.x = x;
      shown.y = y;
      shown.z = z;

      if ahead_x * ahead_x + ahead_y * ahead_y + ahead_z * ahead_z > MOVED {
        shown.heading = facing(ahead_x, ahead_z);
      }

      shown.flap = sin(seconds * bird.beat + bird.weave) * WING_SWING;
      index += 1.0;
    }

    self.shown
  }
}
