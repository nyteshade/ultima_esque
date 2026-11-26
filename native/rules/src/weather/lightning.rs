//! When lightning strikes and how its flash dies. Mirrors `renderer/weather/lightning.js`.

use world::js_number::{cos, max};

use crate::frame_step::frame_length;

/// A storm must be stronger than this, 0–1, for lightning to strike. Same value as
/// `STRIKES_ABOVE` in lightning.js.
pub const STRIKES_ABOVE: f64 = 0.7;

/// How long a storm must have raged before its first strike, in seconds. Same value as
/// `FIRST_WAIT`.
pub const FIRST_WAIT: f64 = 6.0;

/// The shortest and longest wait between one strike and the next, in seconds. Same values
/// as `STRIKE_WAIT`.
pub const STRIKE_WAIT: [f64; 2] = [3.0, 14.0];

/// How long a flash lasts, in seconds. Same value as `FLASH_LIFE`.
pub const FLASH_LIFE: f64 = 0.5;

/// A flash flickers as it dies: its brightness swings about this share of what is left.
/// Same value as `FLICKER_MIDDLE`.
pub const FLICKER_MIDDLE: f64 = 0.55;

/// How far the flicker swings either way. Same value as `FLICKER_SWING`.
pub const FLICKER_SWING: f64 = 0.45;

/// How fast the flicker swings, in radians a second: between four and five flickers in
/// the half second. Same value as `FLICKER_RATE`.
pub const FLICKER_RATE: f64 = 55.0;

/// The shortest and longest delay between a strike and its thunder, in seconds: sound
/// takes about three seconds a kilometer, so these are strikes from 140 m to 1.3 km off.
/// Same values as `THUNDER_DELAY`.
pub const THUNDER_DELAY: [f64; 2] = [0.4, 3.9];

/// How long ago the last strike is taken to have been before there has been one, in
/// seconds. Same value as `LONG_AGO`.
const LONG_AGO: f64 = 10.0;

/// What lightning does in one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flash {
  /// How bright the flash is right now, 0–1. Read by the air (it lights the sky and
  /// whitens the haze) and by the bolt, which shows for as long as the flash.
  pub brightness: f64,
  /// When lightning struck in this frame, the delay before its thunder should be heard,
  /// in seconds. Read by the sound, and by the bolt, which a shorter delay puts nearer.
  pub thunder: Option<f64>,
}

/// Lightning for storms. Strikes come at uneven intervals while the storm is strong; each
/// is a sharp flash that flickers once or twice as it dies.
#[derive(Debug, Clone, PartialEq)]
pub struct Lightning {
  /// How long until the next strike, in seconds of strong storm.
  wait: f64,
  /// How long ago the last strike was, in seconds.
  age: f64,
}

impl Default for Lightning {
  fn default() -> Self {
    Self::new()
  }
}

impl Lightning {
  /// No strike yet.
  #[must_use]
  pub const fn new() -> Self {
    Self {
      wait: FIRST_WAIT,
      age: LONG_AGO,
    }
  }

  /// Moves on by a frame of `dt` seconds, as [`frame_length`] takes it, under a storm of
  /// strength `storm`, 0–1. `random`
  /// is a source of numbers from 0 up to but not 1, as `Math.random` is; a strike draws
  /// from it twice, for the wait to the next and for the thunder's delay.
  pub fn update(&mut self, dt: f64, storm: f64, random: &mut impl FnMut() -> f64) -> Flash {
    let step = frame_length(dt);
    let mut thunder = None;

    self.age += step;

    if storm > STRIKES_ABOVE {
      self.wait -= step;

      if self.wait <= 0.0 {
        self.wait = STRIKE_WAIT[0] + random() * (STRIKE_WAIT[1] - STRIKE_WAIT[0]);
        self.age = 0.0;
        thunder = Some(THUNDER_DELAY[0] + random() * (THUNDER_DELAY[1] - THUNDER_DELAY[0]));
      }
    }

    let brightness = if self.age > FLASH_LIFE {
      0.0
    } else {
      max(0.0, 1.0 - self.age / FLASH_LIFE)
        * (FLICKER_MIDDLE + FLICKER_SWING * cos(self.age * FLICKER_RATE))
    };

    Flash {
      brightness,
      thunder,
    }
  }
}
