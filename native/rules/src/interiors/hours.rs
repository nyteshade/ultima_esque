//! Stretches of the day. Mirrors `renderer/interiors/hours.js`.

use world::js_number::{max, min};

/// The hour after midnight at which the first people are abed: half past twelve. Same
/// value as the `0.5` in `abed`.
const FIRST_ABED: f64 = 0.5;

/// The hour by which everyone is up again: half past five. Same value as the `5.5` in
/// `abed`.
const ALL_UP: f64 = 5.5;

/// Says whether an hour of the day, 0–24, falls inside a stretch of it: true from the
/// start up to, but not at, the end. The stretch is `(from, to)` and may run past
/// midnight: `(17.0, 1.0)` is from five in the evening until one in the morning. With no
/// stretch given, every hour is inside.
pub fn within_hours(hour: f64, hours: Option<(f64, f64)>) -> bool {
  let Some((from, to)) = hours else {
    return true;
  };

  if from <= to {
    hour >= from && hour < to
  } else {
    hour >= from || hour < to
  }
}

/// Says how much of a settlement is abed at an hour of the day, 0–24: 0 with everyone
/// up, 1 with everyone asleep. Nobody until half past midnight, everybody an hour
/// later, and up again over the hour before half past five.
pub fn abed(hour: f64) -> f64 {
  min(1.0, max(0.0, min(hour - FIRST_ABED, ALL_UP - hour)))
}
