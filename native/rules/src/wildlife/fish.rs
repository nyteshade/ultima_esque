//! The school of fish that swims round the camera under the sea: each fish's lane, depth
//! and pace, and where it is now. Mirrors `renderer/wildlife/fish-school.js`, which
//! `fish.js` draws.

use std::f64::consts::PI;

use world::js_number::{cos, max, sin};
use world::rng::Mulberry32;

use crate::facing::{facing, step_across};
use crate::frame_step::frame_length;

/// How many fish swim in the school. Same value as `SCHOOL` in fish-school.js.
pub const SCHOOL: usize = 26;

/// Colours of the fish, as red, green and blue bytes: each takes the next in turn. Same
/// values as `FISH_COLORS` (`#c9d6dc`, `#e0a04a`, `#7fb0c8`, `#d8d07a`).
pub const FISH_COLORS: [[u8; 3]; 4] = [
  [0xc9, 0xd6, 0xdc],
  [0xe0, 0xa0, 0x4a],
  [0x7f, 0xb0, 0xc8],
  [0xd8, 0xd0, 0x7a],
];

/// Seed of the fish's sizes, lanes, depths and paces. Same value as `SEED`.
const SEED: u32 = 31415;

/// The smallest fish, as a share of the model's size. Same value as `SMALLEST`.
const SMALLEST: f64 = 0.7;

/// How much larger the largest fish is, as a share of the model's size. Same value as
/// `SIZE_RANGE`.
const SIZE_RANGE: f64 = 0.9;

/// How far from the camera the nearest fish circles, in meters. Same value as
/// `NEAREST_LANE`.
const NEAREST_LANE: f64 = 3.0;

/// How much further off the furthest fish circles, in meters. Same value as `LANE_RANGE`.
const LANE_RANGE: f64 = 11.0;

/// How fast the slowest fish circles, in radians per second. Same value as `SLOWEST`.
const SLOWEST: f64 = 0.25;

/// How much faster the fastest fish circles, in radians per second. Same value as
/// `PACE_RANGE`.
const PACE_RANGE: f64 = 0.35;

/// The chance that a fish circles one way and not the other. Same value as `SUNWISE`.
const SUNWISE: f64 = 0.5;

/// A whole turn is this many half turns. Same value as the `2` in `Math.PI * 2`.
const HALF_TURNS: f64 = 2.0;

/// The seabed must lie below this height, in meters, for a fish to swim over it. Same
/// value as `SHOAL`.
const SHOAL: f64 = -1.2;

/// A fish keeps this far above the seabed, in meters. Same value as `OFF_THE_BED`.
const OFF_THE_BED: f64 = 0.5;

/// The least depth of water the fish spread themselves through, in meters. Same value as
/// `LEAST_WATER`.
const LEAST_WATER: f64 = 0.3;

/// How fast a tail wags, in radians per second. Same value as `WAG`.
const WAG: f64 = 9.0;

/// How far a tail wags each way, in radians. Same value as `WAG_SWING`.
const WAG_SWING: f64 = 0.6;

/// One fish as it shows after a frame: `ShownFish` in fish-school.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShownFish {
  /// True while it has water enough to swim in.
  pub visible: bool,
  /// Where it is, in meters east.
  pub x: f64,
  /// Its height, in meters.
  pub y: f64,
  /// Where it is, in meters south.
  pub z: f64,
  /// Which way it faces, in radians: 0 is south.
  pub heading: f64,
  /// How far its tail is turned, in radians.
  pub tail: f64,
}

/// The school as it shows after a frame: `ShownSchool` in fish-school.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShownSchool {
  /// True while the camera is under the sea.
  pub visible: bool,
  /// Every one of the [`SCHOOL`], in a fixed order.
  pub fish: [ShownFish; SCHOOL],
}

/// One fish's own size, lane, depth and pace.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fish {
  /// How large it is, as a share of the model's size.
  size: f64,
  /// How far from the camera it circles, in meters.
  lane: f64,
  /// How high in the water it keeps, 0 at the bottom of what the school fills and 1 at
  /// the top.
  depth: f64,
  /// How fast it circles, in radians per second: below zero for the other way round.
  pace: f64,
  /// Where on its circle it starts, in radians.
  start: f64,
}

/// A school of fish that swims around the camera while it is under the sea:
/// `createFishSchool` in fish-school.js.
#[derive(Debug, Clone, PartialEq)]
pub struct FishSchool {
  /// Each fish's own figures, drawn once from [`SEED`].
  school: [Fish; SCHOOL],
  /// The school as it last showed.
  shown: ShownSchool,
  /// Time as the frames have counted it, in seconds.
  seconds: f64,
  /// How far the map runs before it repeats, east and south, in meters.
  map_meters: [f64; 2],
}

impl FishSchool {
  /// The school before its first frame: every fish given its lane, all at the origin.
  /// `map_meters` is how far the map runs before it
  /// repeats, east and south, in meters.
  #[must_use]
  pub fn new(map_meters: [f64; 2]) -> Self {
    let mut rng = Mulberry32::new(SEED);

    Self {
      map_meters,
      school: std::array::from_fn(|_| {
        let size = SMALLEST + rng.next_f64() * SIZE_RANGE;
        let lane = NEAREST_LANE + rng.next_f64() * LANE_RANGE;
        let depth = rng.next_f64();
        let speed = SLOWEST + rng.next_f64() * PACE_RANGE;
        let way = if rng.next_f64() < SUNWISE { 1.0 } else { -1.0 };
        let start = rng.next_f64() * PI * HALF_TURNS;

        Fish {
          size,
          lane,
          depth,
          pace: speed * way,
          start,
        }
      }),
      shown: ShownSchool {
        visible: false,
        fish: [ShownFish {
          visible: true,
          x: 0.0,
          y: 0.0,
          z: 0.0,
          heading: 0.0,
          tail: 0.0,
        }; SCHOOL],
      },
      seconds: 0.0,
    }
  }

  /// How large each fish is, as a share of the model's size, in the school's fixed order.
  #[must_use]
  pub fn sizes(&self) -> [f64; SCHOOL] {
    self.school.map(|fish| fish.size)
  }

  /// Moves the school on by a frame of `dt` seconds and gives it as it now shows. `cx`
  /// and `cz` are where the camera is, in meters east and south; `underwater` is whether
  /// it is under the sea; `floor_at` gives the height of the seabed at a point, all in
  /// meters, so fish stay above it. While the camera is above the water the fish stay
  /// where they were.
  pub fn step(
    &mut self,
    length: f64,
    [cx, cz]: [f64; 2],
    underwater: bool,
    floor_at: impl Fn(f64, f64) -> f64,
  ) -> ShownSchool {
    self.seconds += frame_length(length);
    self.shown.visible = underwater;

    if !underwater {
      return self.shown;
    }

    for (fish, shown) in self.school.iter().zip(&mut self.shown.fish) {
      let angle = fish.start + self.seconds * fish.pace;
      let x = cx + cos(angle) * fish.lane;
      let z = cz + sin(angle) * fish.lane;
      let floor = floor_at(x, z);

      shown.visible = floor < SHOAL;
      shown.heading = facing(
        step_across(x, shown.x, self.map_meters[0]),
        step_across(z, shown.z, self.map_meters[1]),
      );
      shown.x = x;
      shown.y = floor + OFF_THE_BED + fish.depth * max(LEAST_WATER, -floor + SHOAL);
      shown.z = z;
      shown.tail = sin(self.seconds * WAG + fish.start) * WAG_SWING;
    }

    self.shown
  }
}
