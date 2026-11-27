//! The small life in the air near the avatar: over which country, in what light and
//! weather insects fly, how many, where each is and how large it shows. Mirrors
//! `renderer/wildlife/insect-swarm.js`, which `insects.js` draws.

use world::js_number::{cos, max, min, pow, sin};
use world::rng::Mulberry32;

use crate::frame_step::frame_length;
use crate::map_repeat::repeat_fitting;

/// Most insects in the air around the avatar at once. Same value as `SWARM` in
/// insect-swarm.js.
pub const SWARM: usize = 40;

/// [`SWARM`] as the number the share of the swarm that is out is multiplied by.
const SWARM_SIZE: f64 = 40.0;

/// How far from the avatar insects are kept, in meters. Same value as `SWARM_RANGE`.
pub const SWARM_RANGE: f64 = 16.0;

/// Country with enough growth to have insects in it. Same values as `GROWTH`.
pub const GROWTH: [&str; 9] = [
  "grass", "forest", "scrub", "jungle", "savanna", "swamp", "farmland", "road", "hills",
];

/// Colours of the butterflies' wings, as red, green and blue bytes: each insect takes the
/// next in turn. Same values as `WING_COLORS`.
pub const WING_COLORS: [[u8; 3]; 6] = [
  [0xf2, 0xe3, 0x6a],
  [0xf5, 0xf5, 0xf0],
  [0xe8, 0x84, 0x3a],
  [0x7f, 0xb4, 0xe8],
  [0xf2, 0xe3, 0x6a],
  [0xf5, 0xf5, 0xf0],
];

/// Colour of a firefly's light. Same value as `GLOW_COLOR` (`#d8ff7a`).
pub const GLOW_COLOR: [u8; 3] = [0xd8, 0xff, 0x7a];

/// Seed of the insects' places, heights and paces. Same value as `SEED`.
const SEED: u32 = 97531;

/// The square the insects are kept in is this many times [`SWARM_RANGE`] across. Same
/// value as the `2` in `SWARM_RANGE * 2`.
const RANGES_ACROSS: f64 = 2.0;

/// How high over the ground the lowest insect keeps, in meters. Same value as `LOWEST`.
const LOWEST: f64 = 0.4;

/// How much higher the highest insect keeps, in meters. Same value as `HEIGHT_RANGE`.
const HEIGHT_RANGE: f64 = 1.6;

/// Where in its flight an insect starts, in seconds of its own time: up to this. Same
/// value as `PHASE_RANGE`.
const PHASE_RANGE: f64 = 40.0;

/// How fast the slowest insect's own time runs beside the clock. Same value as `SLOWEST`.
const SLOWEST: f64 = 0.6;

/// How much faster the fastest insect's own time runs. Same value as `PACE_RANGE`.
const PACE_RANGE: f64 = 0.8;

/// Below this much daylight, 0–1, it is night: fireflies, and no butterflies. Same value
/// as `NIGHT_BELOW`.
const NIGHT_BELOW: f64 = 0.3;

/// By day the butterflies come out as the light grows: all of them once the daylight is
/// one over this above [`NIGHT_BELOW`]. Same value as `DAWN_GAIN`.
const DAWN_GAIN: f64 = 3.0;

/// The share of the swarm that all the butterflies are. Same value as `DAY_SHARE`.
const DAY_SHARE: f64 = 0.6;

/// The share of the way to the wanted number the swarm goes in a second. Same value as
/// `SWARM_EASE`.
const SWARM_EASE: f64 = 0.5;

/// How much of the swarm must be out, 0–1, before it is seen at all. Same value as
/// `OUT_FROM`.
const OUT_FROM: f64 = 0.02;

/// The wide loop an insect wanders round its own place: meters, then radians per second
/// of its own time east and south. Same values as `WIDE_LOOP`.
const WIDE_LOOP: [f64; 3] = [1.4, 0.7, 0.6];

/// The small quick loop on top of the wide one, the same way. Same values as
/// `QUICK_LOOP`.
const QUICK_LOOP: [f64; 3] = [0.3, 2.3, 1.9];

/// How far an insect bobs up and down, in meters. Same value as `BOB`.
const BOB: f64 = 0.25;

/// How fast an insect bobs, in radians per second of its own time. Same value as
/// `BOB_PACE`.
const BOB_PACE: f64 = 1.3;

/// How fast a firefly blinks, in radians per second of its own time. Same value as
/// `BLINK_PACE`.
const BLINK_PACE: f64 = 1.7;

/// How sharply a firefly blinks: the power its light's sine is raised to. Same value as
/// `BLINK_SHARPNESS`.
const BLINK_SHARPNESS: f64 = 3.0;

/// A firefly's size while dark, in meters. Same value as `FIREFLY_DARK`.
const FIREFLY_DARK: f64 = 0.03;

/// How much a firefly gains at its brightest, in meters. Same value as `FIREFLY_LIT`.
const FIREFLY_LIT: f64 = 0.07;

/// How fast a butterfly's wings beat, in radians per second of its own time. Same value
/// as `WINGBEAT`.
const WINGBEAT: f64 = 14.0;

/// How wide a butterfly shows with its wings closed, as a share of
/// [`BUTTERFLY_WIDTH`]. Same value as `WINGS_CLOSED`.
const WINGS_CLOSED: f64 = 0.25;

/// How much wider it shows with them open, as a share of [`BUTTERFLY_WIDTH`]. Same value
/// as `WINGS_OPENING`.
const WINGS_OPENING: f64 = 0.75;

/// A butterfly's width with its wings wide open, in meters. Same value as
/// `BUTTERFLY_WIDTH`.
const BUTTERFLY_WIDTH: f64 = 0.09;

/// A butterfly's height, in meters. Same value as `BUTTERFLY_HEIGHT`.
const BUTTERFLY_HEIGHT: f64 = 0.07;

/// One insect as it shows after a frame: `ShownInsect` in insect-swarm.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShownInsect {
  /// Where it is, in meters east.
  pub x: f64,
  /// Its height, in meters.
  pub y: f64,
  /// Where it is, in meters south.
  pub z: f64,
  /// How wide it shows, in meters: 0 for one that is not out.
  pub width: f64,
  /// How tall it shows, in meters.
  pub height: f64,
  /// Its scale front to back, which a flat insect has none of: 1 for a butterfly, its
  /// size for a firefly, 0 for one that is not out.
  pub depth: f64,
}

/// The swarm as it shows after a frame: `ShownSwarm` in insect-swarm.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShownSwarm {
  /// True while any insect is out.
  pub visible: bool,
  /// True in the dark, when the insects are fireflies: lights of [`GLOW_COLOR`] that add
  /// to the picture. By day each has its own of the [`WING_COLORS`].
  pub night: bool,
  /// Every one of the [`SWARM`], in a fixed order.
  pub insects: [ShownInsect; SWARM],
}

/// One insect's own place on the ground and its own rhythms.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Insect {
  /// Its place in the square the swarm is kept in, in meters east.
  x: f64,
  /// Its place in that square, in meters south.
  z: f64,
  /// How high over the ground it keeps, in meters.
  height: f64,
  /// Where in its flight it starts, in seconds of its own time.
  phase: f64,
  /// How fast its own time runs beside the clock.
  pace: f64,
}

/// Brings a distance from the avatar into the square the insects are kept in, `span`
/// being how far the square runs along this axis, all in meters: the same less whole
/// squares, from minus half the span up to half. Mirrors `wrap`.
fn wrap(value: f64, span: f64) -> f64 {
  ((value % span) + span) % span - span / RANGES_ACROSS
}

/// Says how much of the swarm should be out over the terrain with this catalog ID, with
/// `day` of daylight and air that is `calm` and dry, each 0–1: every firefly on a calm
/// night, six butterflies in ten on a calm day, and none over bare country. Mirrors
/// `insectsWanted`.
#[must_use]
pub fn insects_wanted(terrain: &str, day: f64, calm: f64) -> f64 {
  if !GROWTH.contains(&terrain) {
    return 0.0;
  }

  calm
    * if day < NIGHT_BELOW {
      1.0
    } else {
      min(1.0, (day - NIGHT_BELOW) * DAWN_GAIN) * DAY_SHARE
    }
}

/// The small life in the air near the avatar: `createInsectSwarm` in insect-swarm.js.
/// The insects belong to the ground, not to the avatar: each keeps its place as the
/// avatar walks past, and one left behind turns up again ahead. The square they are kept
/// in is as near twice [`SWARM_RANGE`] on a side as fits the map a whole number of times
/// each way, by the one rule of `map_repeat`, so the insects are in the same places a
/// whole map east or south, on a map of any size.
#[derive(Debug, Clone, PartialEq)]
pub struct InsectSwarm {
  /// Each insect's own figures, drawn once from [`SEED`].
  insects: [Insect; SWARM],
  /// Time as the frames have counted it, in seconds.
  seconds: f64,
  /// How much of the swarm is out, 0–1.
  share: f64,
  /// How far the square the insects are kept in runs, east and south, in meters.
  square: [f64; 2],
}

/// One frame of what the swarm lives in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwarmAir<'terrain> {
  /// Where the avatar is, in meters east and south.
  pub avatar: [f64; 2],
  /// Catalog ID of the terrain under the avatar; empty under water.
  pub terrain: &'terrain str,
  /// How much daylight there is, 0–1.
  pub day: f64,
  /// How calm and dry the air is, 0–1.
  pub calm: f64,
}

impl InsectSwarm {
  /// The swarm before its first frame: every insect given its place, none out.
  /// `map_meters` is how far the map runs before it repeats, east and south, in meters.
  #[must_use]
  pub fn new(map_meters: [f64; 2]) -> Self {
    let mut rng = Mulberry32::new(SEED);
    let square = map_meters.map(|map| repeat_fitting(SWARM_RANGE * RANGES_ACROSS, map));

    Self {
      square,
      insects: std::array::from_fn(|_| {
        let x = rng.next_f64() * square[0];
        let z = rng.next_f64() * square[1];
        let height = LOWEST + rng.next_f64() * HEIGHT_RANGE;
        let phase = rng.next_f64() * PHASE_RANGE;
        let pace = SLOWEST + rng.next_f64() * PACE_RANGE;

        Insect {
          x,
          z,
          height,
          phase,
          pace,
        }
      }),
      seconds: 0.0,
      share: 0.0,
    }
  }

  /// Moves the swarm on by a frame of `dt` seconds and gives it as it now shows.
  /// `ground_at` is the ground's height at a point, all in meters.
  pub fn step(
    &mut self,
    length: f64,
    air: &SwarmAir<'_>,
    ground_at: impl Fn(f64, f64) -> f64,
  ) -> ShownSwarm {
    let dt = frame_length(length);
    let [x, z] = air.avatar;
    let night = air.day < NIGHT_BELOW;

    self.seconds += dt;
    self.share +=
      (insects_wanted(air.terrain, air.day, air.calm) - self.share) * min(1.0, dt * SWARM_EASE);

    let (seconds, share) = (self.seconds, self.share);
    let mut index = 0.0;

    ShownSwarm {
      visible: share > OUT_FROM,
      night,
      insects: self.insects.map(|insect| {
        let t = seconds * insect.pace + insect.phase;
        let px = x
          + wrap(insect.x - x, self.square[0])
          + sin(t * WIDE_LOOP[1]) * WIDE_LOOP[0]
          + sin(t * QUICK_LOOP[1]) * QUICK_LOOP[0];
        let pz = z
          + wrap(insect.z - z, self.square[1])
          + cos(t * WIDE_LOOP[2]) * WIDE_LOOP[0]
          + cos(t * QUICK_LOOP[2]) * QUICK_LOOP[0];
        let out = index < share * SWARM_SIZE;
        let blink = pow(max(0.0, sin(t * BLINK_PACE)), BLINK_SHARPNESS);
        let flap = WINGS_CLOSED + WINGS_OPENING * sin(t * WINGBEAT).abs();
        let firefly = FIREFLY_DARK + FIREFLY_LIT * blink;
        let [width, height, depth] = if !out {
          [0.0, 0.0, 0.0]
        } else if night {
          [firefly, firefly, firefly]
        } else {
          [BUTTERFLY_WIDTH * flap, BUTTERFLY_HEIGHT, 1.0]
        };

        index += 1.0;

        ShownInsect {
          x: px,
          y: ground_at(px, pz) + insect.height + sin(t * BOB_PACE) * BOB,
          z: pz,
          width,
          height,
          depth,
        }
      }),
    }
  }
}
