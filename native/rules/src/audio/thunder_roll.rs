//! One roll of thunder: slowed noise through a filter that closes as the roll dies away.
//! Mirrors `renderer/audio/thunder-roll.js`.

use super::filter_shape::FilterShape;

/// Thunder is the loop of noise played at this share of its recorded speed. Same value as
/// `THUNDER_RATE` in thunder-roll.js.
pub const THUNDER_RATE: f64 = 0.35;

/// The filter thunder is heard through lets the low sounds pass. Same value as
/// `THUNDER_FILTER`.
pub const THUNDER_FILTER: FilterShape = FilterShape::Lowpass;

/// The filter opens here, in hertz, and closes, exponentially, to [`THUNDER_TO`] over
/// [`THUNDER_CLOSE_SECONDS`]: a crack that sinks to a rumble. Same value as
/// `THUNDER_FROM`.
pub const THUNDER_FROM: f64 = 900.0;

/// Where the filter has closed to, in hertz. Same value as `THUNDER_TO`.
pub const THUNDER_TO: f64 = 90.0;

/// How long the filter takes to close, in seconds. Same value as `THUNDER_CLOSE_SECONDS`.
pub const THUNDER_CLOSE_SECONDS: f64 = 2.5;

/// How long the roll takes to rise, in a straight line, from silence, in seconds. Same
/// value as `THUNDER_ATTACK_SECONDS`.
pub const THUNDER_ATTACK_SECONDS: f64 = 0.05;

/// The loudness the roll has died away to, exponentially, by [`THUNDER_FADE_SECONDS`]
/// after its start. Same value as `THUNDER_END_LEVEL`.
pub const THUNDER_END_LEVEL: f64 = 0.001;

/// When the roll has died away, in seconds after its start. Same value as
/// `THUNDER_FADE_SECONDS`.
pub const THUNDER_FADE_SECONDS: f64 = 3.5;

/// The roll starts up to this many seconds into the loop of noise. Same value as
/// `THUNDER_START_RANGE`.
pub const THUNDER_START_RANGE: f64 = 2.0;

/// How long the noise of the roll plays, in seconds. Same value as `THUNDER_SECONDS`.
pub const THUNDER_SECONDS: f64 = 3.6;

/// How loud thunder is from a strike right overhead, 0–1. Same value as `THUNDER_LEVEL`.
pub const THUNDER_LEVEL: f64 = 0.5;

/// What changes from one roll of thunder to the next; the rest are the constants of this
/// file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThunderPlan {
  /// How loud the roll gets, 0–1.
  pub level: f64,
  /// How far into the loop of noise the roll starts, in seconds.
  pub offset: f64,
}

/// How loud a roll of thunder is, 0–1, when the sound takes `delay` seconds to arrive
/// after the flash, further off being later and fainter, and `share` of the weather's
/// sound reaches the listener, 0–1 ([`crate::audio::weather_share`]): less under a roof,
/// none under the sea.
#[must_use]
pub fn thunder_level(delay: f64, share: f64) -> f64 {
  THUNDER_LEVEL / (1.0 + delay) * share
}

/// Works out one roll of thunder that gets as loud as `level`, 0–1. `random` is a source
/// of numbers from 0 up to but not 1, as `Math.random` is; one draw is taken.
pub fn thunder_plan(level: f64, random: &mut impl FnMut() -> f64) -> ThunderPlan {
  ThunderPlan {
    level,
    offset: random() * THUNDER_START_RANGE,
  }
}
