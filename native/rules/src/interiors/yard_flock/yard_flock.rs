//! What a village's animals do.

use super::yard_animal::YardAnimal;
use crate::frame_step::frame_length;
use crate::wildlife::leg_swing;
use std::f64::consts::PI;
use world::js_number::{cos, max, min, round, sin, to_uint32};
use world::rng::Mulberry32;

/// How fast a hen pecks, in radians of its nod a second. Same value as `PECK_RATE` in
/// yard-flock.js.
const PECK_RATE: f64 = 6.25;

/// How many animals a village keeps. Same value as `ANIMALS`.
pub const ANIMALS: usize = 12;

/// How many of them are hens; the rest are sheep. Same value as `HENS`.
pub const HENS: usize = 8;

/// The colours hens come in: a hen's is the one at its number, counted round. Same
/// values as `FEATHERS`.
pub const FEATHERS: [&str; 4] = ["#e6dfcf", "#8a5a34", "#3a3028", "#c9a86a"];

/// How fast a hen scuttles, in meters per second. Same value as `HEN_PACE`.
const HEN_PACE: f64 = 1.3;

/// How fast a sheep ambles, in meters per second. Same value as `SHEEP_PACE`.
const SHEEP_PACE: f64 = 0.6;

/// Below this much daylight, 0–1, the hens are shut in and the sheep lie down. Same
/// value as `NIGHT_BELOW`.
const NIGHT_BELOW: f64 = 0.22;

/// How far inside the walls the animals keep, in meters. Same value as `MARGIN`.
const MARGIN: f64 = 3.0;

/// How far a sheep's body sinks when it lies down, in meters. Same value as `LIES_LOW`.
const LIES_LOW: f64 = 0.34;

/// How far a lying sheep's legs fold, in radians. Same value as `FOLDED`.
const FOLDED: f64 = 1.45;

/// How far a sheep's neck is lowered walking, in radians. Same value as `NECK_WALKING`.
const NECK_WALKING: f64 = 0.1;

/// The same lying down. Same value as `NECK_LYING`.
const NECK_LYING: f64 = 0.5;

/// The same grazing. Same value as `NECK_GRAZING`.
const NECK_GRAZING: f64 = 1.25;

/// What half the place's width and depth are multiplied by to seed the draw; the longest
/// first turn, in radians, and first rest, in seconds. Same values as in
/// `createYardFlock`.
const SEED_PER_WIDTH: f64 = 7.0;
/// See [`SEED_PER_WIDTH`].
const SEED_PER_DEPTH: f64 = 3.0;
/// See [`SEED_PER_WIDTH`].
const FIRST_TURN: f64 = 6.0;
/// See [`SEED_PER_WIDTH`].
const FIRST_REST: f64 = 4.0;

/// How fast an animal gets up, against how fast it lies down; the chance each second
/// that a walking animal turns of its own accord; the least and the spread of the turn
/// away from something in its way, in half turns; the spread of a turn of its own, in
/// radians; the chance it then rests, the shortest rest, and the longest more a hen and
/// a sheep rest, in seconds. Same values as in `createYardFlock`.
const RISES_FASTER: f64 = 2.0;
/// See [`RISES_FASTER`].
const TURNS_PER_SECOND: f64 = 0.5;
/// See [`RISES_FASTER`].
const TURN_AWAY_LEAST: f64 = 0.6;
/// See [`RISES_FASTER`].
const TURN_AWAY_RANGE: f64 = 0.8;
/// See [`RISES_FASTER`].
const TURN_OWN: f64 = 2.0;
/// See [`RISES_FASTER`].
const RESTS: f64 = 0.6;
/// See [`RISES_FASTER`].
const REST_LEAST: f64 = 0.5;
/// See [`RISES_FASTER`].
const HEN_REST: f64 = 3.0;
/// See [`RISES_FASTER`].
const SHEEP_REST: f64 = 9.0;

/// How fast an animal's step runs, in radians per second of walking; how far through
/// its walk a sheep's legs go for each radian of that and how far they swing each way,
/// in radians (slower and less far than a grazer's in a herd, in the same order: the
/// order is `wildlife::leg_swing`, the one rule of how four legs walk); how deep a hen pecks, in
/// radians; how fast a sheep's neck follows, as the share of the way per second; and
/// how far down a sheep must be to rest its head. Same values as in `createYardFlock`.
const STRIDE_RATE: f64 = 9.0;
/// See [`STRIDE_RATE`].
const LEG_RATE: f64 = 0.6;
/// See [`STRIDE_RATE`].
const LEG_SWING: f64 = 0.4;
/// See [`STRIDE_RATE`].
const PECK_DEPTH: f64 = 0.5;
/// See [`STRIDE_RATE`].
const NECK_RATE: f64 = 2.0;
/// See [`STRIDE_RATE`].
const HEAD_DOWN_FROM: f64 = 0.5;

/// A village's animals: hens that peck and scuttle about, and a few sheep that drift
/// across the green. At night the hens go in to roost and the sheep lie down. Mirrors
/// `createYardFlock` in `renderer/interiors/yard-flock.js`.
#[derive(Debug, Clone, PartialEq)]
pub struct YardFlock {
  /// Half the place's width, in meters.
  half_w: f64,
  /// Half the place's depth, in meters.
  half_d: f64,
  /// The animals, hens first.
  animals: Vec<YardAnimal>,
  /// Time as the frames have counted it, in seconds.
  seconds: f64,
}

impl YardFlock {
  /// The animals of a place `half_w` by `half_d` meters from its middle, each where the
  /// place's own size puts it.
  pub fn new(half_w: f64, half_d: f64) -> Self {
    let seed = round(half_w * SEED_PER_WIDTH + half_d * SEED_PER_DEPTH);
    let mut rng = Mulberry32::new(to_uint32(seed));
    let animals = (0..ANIMALS)
      .map(|index| {
        let hen = index < HENS;

        YardAnimal {
          hen,
          x: (rng.next_f64() - 0.5) * half_w,
          z: (rng.next_f64() - 0.5) * half_d,
          y: 0.0,
          turn: rng.next_f64() * FIRST_TURN,
          rest: rng.next_f64() * FIRST_REST,
          pace: if hen { HEN_PACE } else { SHEEP_PACE },
          stride: 0.0,
          down: 0.0,
          shown: true,
          walking: false,
          nod: 0.0,
          legs: (!hen).then_some([0.0; 4]),
          neck: 0.0,
        }
      })
      .collect();

    Self {
      half_w,
      half_d,
      animals,
      seconds: 0.0,
    }
  }

  /// The animals as they are now, hens first.
  pub fn animals(&self) -> &[YardAnimal] {
    &self.animals
  }

  /// Lets a frame that lasted `lasted` seconds pass, taken as [`frame_length`] takes it. `day` is how much daylight there is, 0–1,
  /// `blocked` is true where nothing can stand, and `random` gives a number from 0 up to
  /// 1 each time it is called: what decides when an animal turns and how long it rests.
  pub fn update(
    &mut self,
    lasted: f64,
    day: f64,
    blocked: impl Fn(f64, f64) -> bool,
    random: &mut impl FnMut() -> f64,
  ) {
    let dt = frame_length(lasted);

    self.seconds += dt;

    // After dark the hens are shut in to roost and the sheep lie down where they are.
    let night = day < NIGHT_BELOW;

    for animal in &mut self.animals {
      animal.shown = !animal.hen || !night;
      animal.down = min(
        1.0,
        max(
          0.0,
          animal.down + if night { dt } else { -dt * RISES_FASTER },
        ),
      );

      let walking = animal.rest <= 0.0 && animal.down <= 0.0;

      animal.walking = walking;

      if walking {
        let x = animal.x + sin(animal.turn) * animal.pace * dt;
        let z = animal.z + cos(animal.turn) * animal.pace * dt;
        let stopped =
          x.abs() > self.half_w - MARGIN || z.abs() > self.half_d - MARGIN || blocked(x, z);

        if stopped || random() < dt * TURNS_PER_SECOND {
          animal.turn += if stopped {
            PI * (TURN_AWAY_LEAST + random() * TURN_AWAY_RANGE)
          } else {
            (random() - 0.5) * TURN_OWN
          };
          animal.rest = if random() < RESTS {
            REST_LEAST + random() * if animal.hen { HEN_REST } else { SHEEP_REST }
          } else {
            0.0
          };
        } else {
          animal.x = x;
          animal.z = z;
          animal.stride += dt * STRIDE_RATE;
        }
      } else {
        animal.rest -= dt;
      }

      animal.y = if animal.hen {
        0.0
      } else {
        -LIES_LOW * animal.down
      };

      if let Some(legs) = &mut animal.legs {
        for (leg, swing) in (0_u8..).zip(legs.iter_mut()) {
          *swing = if walking {
            leg_swing(animal.stride * LEG_RATE, f64::from(leg), LEG_SWING)
          } else {
            (if leg < 2 { FOLDED } else { -FOLDED }) * animal.down
          };
        }

        let lowered = if walking {
          NECK_WALKING
        } else if animal.down > HEAD_DOWN_FROM {
          NECK_LYING
        } else {
          NECK_GRAZING
        };

        animal.neck += (lowered - animal.neck) * min(1.0, dt * NECK_RATE);
      } else {
        let peck = max(0.0, sin(self.seconds * PECK_RATE + animal.turn));

        animal.nod = if walking { 0.0 } else { peck * PECK_DEPTH };
      }
    }
  }
}
