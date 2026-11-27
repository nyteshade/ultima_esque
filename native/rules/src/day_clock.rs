//! The clock of the day: what hour it is and how many days have passed. Mirrors the clock
//! inside `createDaylight` in `renderer/daylight.js`: the first lines of `update`, and
//! `skip`.

use crate::daylight::{START_DAYS, START_HOUR};
use crate::frame_step::frame_length;

/// How long a full day lasts, in real seconds: 24 minutes, so one game hour passes each
/// minute. Same value as `DAY_SECONDS` in daylight.js (`24 * 60`).
pub const DAY_SECONDS: f64 = 1440.0;

/// Hours in a day. Same value as the `24`s in daylight.js.
const HOURS_PER_DAY: f64 = 24.0;

/// How long an hour of the world's clock lasts, in real seconds: 60. Same value as
/// `WORLD_HOUR_SECONDS` in `renderer/terrain/wet-ground.js`.
pub const HOUR_SECONDS: f64 = DAY_SECONDS / HOURS_PER_DAY;

/// The time of day and the days gone by. Hand both to `Daylight::at` for the light then.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DayClock {
  /// Time of day, 0–24.
  pub hour: f64,
  /// Whole days that have passed.
  pub days: f64,
}

impl DayClock {
  /// The clock as the browser version starts it: ten in the morning of the fourth day.
  pub const START: Self = Self {
    hour: START_HOUR,
    days: START_DAYS,
  };

  /// A clock at `hour` of the day the browser version starts on.
  #[must_use]
  pub fn at_hour(hour: f64) -> Self {
    Self {
      hour,
      days: START_DAYS,
    }
  }

  /// Moves the clock on by a frame of `seconds` of real time, as [`frame_length`] takes
  /// it: a frame that is not a finite length leaves the clock where it is, and none moves
  /// it by more than the longest step, so at most one midnight is passed. To set the clock
  /// on by more, use [`Self::skip`]. Mirrors the first lines of `update`.
  pub fn advance(&mut self, seconds: f64) {
    self.hour += frame_length(seconds) / DAY_SECONDS * HOURS_PER_DAY;

    if self.hour >= HOURS_PER_DAY {
      self.hour -= HOURS_PER_DAY;
      self.days += 1.0;
    }
  }

  /// Jumps the clock forward by `hours`, 0 or more, over as many midnights as that takes.
  /// Mirrors `skip`.
  pub fn skip(&mut self, hours: f64) {
    self.hour += hours;

    while self.hour >= HOURS_PER_DAY {
      self.hour -= HOURS_PER_DAY;
      self.days += 1.0;
    }
  }
}
