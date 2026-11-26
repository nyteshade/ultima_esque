//! The light at a moment of the day: where the sun and the moon are, which of them lights
//! the world, how strongly and in what colour. Mirrors `update` in
//! `renderer/daylight.js`, without its clock: the hour and the day are given.
//!
//! The sun rises in the east at 06:00, climbs to the south at noon and sets in the west
//! at 18:00. After dark the moon, opposite the sun, takes over as a dim blue light.

use std::f64::consts::PI;

use world::js_number::{cos, max, sin};
use world::noise::smoothstep;

use crate::color::{Rgb, lerp, srgb_to_linear};

/// How many days the moon takes to go from new to full and back. Same value as
/// `LUNAR_DAYS` in `renderer/moon.js`.
pub const LUNAR_DAYS: f64 = 8.0;

/// The hour the clock starts at. Same value as the starting `hour` in daylight.js.
pub const START_HOUR: f64 = 10.0;

/// How many whole days have passed when the clock starts. Same value as the starting
/// `days` in daylight.js.
pub const START_DAYS: f64 = 3.0;

/// Hours in a day. Same value as the `24`s in daylight.js.
const HOURS_PER_DAY: f64 = 24.0;

/// A full turn is this many times pi, in radians. Same value as `Math.PI * 2`.
const PIS_IN_A_TURN: f64 = 2.0;

/// The hour the sun rises due east. Same value as `state.hour - 6`.
const SUNRISE_HOUR: f64 = 6.0;

/// The darkest night, under a new moon, is this bright, and a full moon adds the second.
/// Same values as `0.2 + 0.8 * …`.
const MOONLESS: f64 = 0.2;
/// See [`MOONLESS`].
const MOON_ADDS: f64 = 0.8;

/// Half, twice: the moon's lit share is `0.5 - 0.5 * cos(phase)`.
const HALF: f64 = 0.5;

/// How high the sun's arc reaches, as a share of a quarter circle overhead. Same value as
/// `height * 0.92`.
const ARC_HEIGHT: f64 = 0.92;

/// How far the arcs of the sun and the moon lean to the south. Same value as both `0.38`s.
const SOUTH_LEAN: f64 = 0.38;

/// Sines of the sun's turn between which night gives way to day. Same values as
/// `smoothstep(-0.24, 0.2, height)`.
const DAY_FROM: f64 = -0.24;
/// See [`DAY_FROM`].
const DAY_FULL: f64 = 0.2;

/// The glow of sunrise and sunset is strongest with the sun this far below the horizon,
/// and reaches the second either side, both as sines of its turn. Same values as
/// `Math.abs(height + 0.02) / 0.3`.
const GLOW_BELOW: f64 = 0.02;
/// See [`GLOW_BELOW`].
const GLOW_REACH: f64 = 0.3;

/// Sine of the sun's turn above which the sun lights the world and at or below which the
/// moon does. Same value as `height > -0.04`, and as the low edge of the sun's strength.
const SUN_LIGHTS_FROM: f64 = -0.04;

/// Sine of the sun's turn at which its light is full. Same value as
/// `smoothstep(-0.04, 0.3, height)`.
const SUN_FULL: f64 = 0.3;

/// The lowest the sun's light sits above the horizon, so a rising or setting sun rakes
/// across the ground instead of lighting it from below. Same value as
/// `Math.max(0.06, state.sun.y)`.
const LOWEST_SUNLIGHT: f64 = 0.06;

/// The same for moonlight. Same value as `Math.max(0.2, state.moon.y)`.
const LOWEST_MOONLIGHT: f64 = 0.2;

/// Sine of the sun's turn at which sunlight has lost its orange. Same value as
/// `smoothstep(0, 0.45, height)`.
const WHITE_FROM: f64 = 0.45;

/// Strength of a full moon's light, as a share of noon sun. Same value as `0.36`.
const MOONLIGHT: f64 = 0.36;

/// Sine of the sun's turn below which the moon's light is full. Same value as
/// `smoothstep(-0.26, -0.04, height)`.
const MOON_FULL_BELOW: f64 = -0.26;

/// Sky light at night under a new moon, what a full moon adds and what full day adds, as
/// shares of midday. Same values as `0.2 + 0.08 * moonlit + 0.8 * state.day`.
const AMBIENT_NIGHT: f64 = 0.2;
/// See [`AMBIENT_NIGHT`].
const AMBIENT_MOON: f64 = 0.08;
/// See [`AMBIENT_NIGHT`].
const AMBIENT_DAY: f64 = 0.8;

/// How far the horizon is pulled toward the glow at its strongest. Same value as
/// `state.dusk * 0.6`.
const HORIZON_GLOW: f64 = 0.6;

/// Sunlight at noon. Same value as `noon` in daylight.js.
const NOON: [u8; 3] = [0xff, 0xf0, 0xd2];

/// Sunlight near the horizon. Same value as `low` in daylight.js.
const LOW: [u8; 3] = [0xff, 0x9a, 0x5a];

/// Moonlight. Same value as `moonlight` in daylight.js.
const MOONLIGHT_COLOR: [u8; 3] = [0x9d, 0xb4, 0xff];

/// The horizon by day. Same value as `dayHorizon` in daylight.js.
const DAY_HORIZON: [u8; 3] = [0xc4, 0xd8, 0xec];

/// The horizon by night. Same value as `nightHorizon` in daylight.js.
const NIGHT_HORIZON: [u8; 3] = [0x0a, 0x10, 0x1c];

/// The glow of sunrise and sunset. Same value as `glow` in daylight.js.
const GLOW: [u8; 3] = [0xf0, 0xa5, 0x6a];

/// The light at one moment. Directions are unit vectors with x east, y up and z south.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Daylight {
  /// Phase of the moon: 0 new, 0.5 full, back to new at 1.
  pub moon_phase: f64,
  /// How much daylight there is: 0 at night, 1 by mid-morning.
  pub day: f64,
  /// How strong the sunrise or sunset glow is, 0–1.
  pub dusk: f64,
  /// Toward the sun. It points below the horizon at night.
  pub sun: [f64; 3],
  /// Toward the moon, opposite the sun.
  pub moon: [f64; 3],
  /// Toward whichever of the sun and moon is lighting the world, lifted off the horizon.
  /// The `lightDirection` that daylight.js keeps for the shadow light.
  pub light_direction: [f64; 3],
  /// Colour of that light.
  pub light_color: Rgb,
  /// Strength of that light, as a share of noon sun.
  pub light_level: f64,
  /// Sky light, as a share of midday.
  pub ambient: f64,
  /// Colour of the horizon and of distant haze.
  pub horizon: Rgb,
}

/// A vector scaled to length 1. Mirrors `Vector3.normalize` in three.js, which multiplies
/// by one over the length and leaves a vector of no length alone.
fn normalized([x, y, z]: [f64; 3]) -> [f64; 3] {
  let length = (x * x + y * y + z * z).sqrt();
  // `this.length() || 1`: zero and NaN both give 1.
  let divisor = if length == 0.0 || length.is_nan() {
    1.0
  } else {
    length
  };
  let scalar = 1.0 / divisor;

  [x * scalar, y * scalar, z * scalar]
}

impl Daylight {
  /// The light at `hour` of the day, 0–24, when `days` whole days have passed. The days
  /// only turn the moon through its phases.
  ///
  /// Every part goes through `Math.sin` or `Math.cos` in the JavaScript, so an answer can
  /// differ from it in the last places.
  #[must_use]
  pub fn at(hour: f64, days: f64) -> Self {
    let moon_phase = ((days + hour / HOURS_PER_DAY) / LUNAR_DAYS) % 1.0;
    // A full moon lights the night; a new moon leaves it to the stars.
    let moonlit = MOONLESS + MOON_ADDS * (HALF - HALF * cos(moon_phase * PI * PIS_IN_A_TURN));
    let turn = (hour - SUNRISE_HOUR) / HOURS_PER_DAY * PI * PIS_IN_A_TURN;
    let height = sin(turn);
    let sun = normalized([cos(turn), height * ARC_HEIGHT, SOUTH_LEAN]);
    // `multiplyScalar(-1)`, which only turns the signs over, then `setZ(0.38)`.
    let moon = normalized([-sun[0], -sun[1], SOUTH_LEAN]);
    let day = smoothstep(DAY_FROM, DAY_FULL, height);
    let dusk = max(0.0, 1.0 - (height + GLOW_BELOW).abs() / GLOW_REACH);
    let (light_direction, light_color, light_level) = if height > SUN_LIGHTS_FROM {
      (
        normalized([sun[0], max(LOWEST_SUNLIGHT, sun[1]), sun[2]]),
        lerp(
          srgb_to_linear(LOW),
          srgb_to_linear(NOON),
          smoothstep(0.0, WHITE_FROM, height),
        ),
        smoothstep(SUN_LIGHTS_FROM, SUN_FULL, height),
      )
    } else {
      (
        normalized([moon[0], max(LOWEST_MOONLIGHT, moon[1]), moon[2]]),
        srgb_to_linear(MOONLIGHT_COLOR),
        MOONLIGHT * moonlit * (1.0 - smoothstep(MOON_FULL_BELOW, SUN_LIGHTS_FROM, height)),
      )
    };
    // The afterglow dies with the light: an orange horizon under a black sky would make
    // distant hills glow.
    let horizon = lerp(
      lerp(
        srgb_to_linear(NIGHT_HORIZON),
        srgb_to_linear(DAY_HORIZON),
        day,
      ),
      srgb_to_linear(GLOW),
      dusk * HORIZON_GLOW * day.sqrt(),
    );

    Self {
      moon_phase,
      day,
      dusk,
      sun,
      moon,
      light_direction,
      light_color,
      light_level,
      ambient: AMBIENT_NIGHT + AMBIENT_MOON * moonlit + AMBIENT_DAY * day,
      horizon,
    }
  }
}
