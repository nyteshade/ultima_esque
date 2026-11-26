//! The rain's pocking of any water near the avatar with small rings. Mirrors
//! `createRainRings` in `renderer/outdoor-life-rule.js`.

use world::js_number::min;

use crate::RING_COUNT;
use crate::frame_step::frame_length;

/// How many drops a second the hardest rain is counted as near the avatar. Same value as
/// `DROPS_A_SECOND` in outdoor-life-rule.js.
const DROPS_A_SECOND: f64 = 60.0;

/// The side of the square round the avatar the drops fall in, in meters. Same value as
/// `RAIN_SQUARE`.
const RAIN_SQUARE: f64 = 30.0;

/// A draw from 0 to 1 is centred on zero by taking this away. Same value as the `0.5`s
/// in `createRainRings`.
const HALF: f64 = 0.5;

/// Water must be this deep for a drop to leave a ring on it, in meters. Same value as
/// `DROP_DEPTH`.
const DROP_DEPTH: f64 = 0.05;

/// How far across the smallest drop's ring grows, in meters. Same value as
/// `SMALLEST_DROP_RING`.
const SMALLEST_DROP_RING: f64 = 0.5;

/// How much wider the widest drop's ring grows, in meters. Same value as
/// `DROP_RING_RANGE`.
const DROP_RING_RANGE: f64 = 0.7;

/// How hard it is taken to be falling, 0–1, from how hard it is said to be: nothing for
/// what is not a number above zero, and no more than the hardest rain. Mirrors
/// `rainShare`.
fn rain_share(fall: f64) -> f64 {
  if fall > 0.0 { min(1.0, fall) } else { 0.0 }
}

/// A ring a drop starts on the water: `Ring` in outdoor-life-rule.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DropRing {
  /// Middle of the ring, in meters east.
  pub x: f64,
  /// Middle of the ring, in meters south.
  pub z: f64,
  /// How far across it grows, in meters.
  pub size: f64,
}

/// One frame of rain: where it falls and how hard.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rain {
  /// The avatar's place, in meters east and south.
  pub avatar: [f64; 2],
  /// How hard it is falling, 0–1.
  pub fall: f64,
  /// True where what falls is snow, which leaves water unmarked.
  pub freezing: bool,
  /// Height of mean sea level, in meters.
  pub sea: f64,
}

/// The rain's rings on the water near the avatar: `createRainRings`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RainRings {
  /// Drops owed to the water: whole ones fall this frame and the part of one is kept.
  drops: f64,
}

impl Default for RainRings {
  fn default() -> Self {
    Self::new()
  }
}

impl RainRings {
  /// No rain has fallen yet.
  #[must_use]
  pub fn new() -> Self {
    Self { drops: 0.0 }
  }

  /// Moves on by a frame of `dt` seconds, taken as `frame_length` has it, and gives the
  /// rings this frame's drops start: never more than there are rings to show them
  /// ([`RING_COUNT`]), whatever it is told. A fall that is not a number above zero is no
  /// rain. `ground_at` is the height of the ground at a point, all in meters; `random` is
  /// a source of numbers from 0 up to but not 1.
  pub fn step(
    &mut self,
    dt: f64,
    rain: &Rain,
    ground_at: impl Fn(f64, f64) -> f64,
    random: &mut impl FnMut() -> f64,
  ) -> Vec<DropRing> {
    let [x, z] = rain.avatar;
    let mut rings = Vec::new();

    self.drops += frame_length(dt)
      * DROPS_A_SECOND
      * if rain.freezing {
        0.0
      } else {
        rain_share(rain.fall)
      };

    // No more drops are let fall in a frame than there are rings to show them; the
    // whole drops beyond that are lost, and only the part of a drop is carried on.
    // Counted two ways at once, which is JavaScript's `Math.min(RING_COUNT, floor(drops))`.
    let mut falling = self.drops.floor();
    let mut rings_left = RING_COUNT;

    self.drops -= self.drops.floor();

    while falling >= 1.0 && rings_left > 0 {
      let rx = x + (random() - HALF) * RAIN_SQUARE;
      let rz = z + (random() - HALF) * RAIN_SQUARE;

      if ground_at(rx, rz) < rain.sea - DROP_DEPTH {
        rings.push(DropRing {
          x: rx,
          z: rz,
          size: SMALLEST_DROP_RING + random() * DROP_RING_RANGE,
        });
      }

      falling -= 1.0;
      rings_left -= 1;
    }

    rings
  }
}
