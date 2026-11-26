//! How flames waver. Mirrors `flickerLevel` in `renderer/interiors/flicker.js`.

use world::js_number::sin;

/// The share of its steady brightness a flame keeps on average. Same value as `STEADY`.
const STEADY: f64 = 0.88;

/// How much of its brightness goes with the quick waver. Same value as `QUICK`.
const QUICK: f64 = 0.09;

/// How much of its brightness goes with the slow waver. Same value as `SLOW`.
const SLOW: f64 = 0.05;

/// How fast the two parts of the quick waver and the slow waver run, in radians a
/// second, and how far each flame is out of step with the next in the first and the
/// last, in radians. Same values as in `flickerLevel`.
const QUICK_RATE: f64 = 13.7;
/// See [`QUICK_RATE`].
const QUICK_STEP: f64 = 2.1;
/// See [`QUICK_RATE`].
const QUICK_BEAT: f64 = 7.3;
/// See [`QUICK_RATE`].
const SLOW_RATE: f64 = 2.3;
/// See [`QUICK_RATE`].
const SLOW_STEP: f64 = 1.7;

/// The share of its steady brightness the place's flame `index`, from 0, gives at
/// `seconds`: each wavers a little out of step with the others. A light's brightness is
/// its steady brightness times this, times how much of the fires' light is left.
pub fn flicker_level(seconds: f64, index: f64) -> f64 {
  let fast = sin(seconds * QUICK_RATE + index * QUICK_STEP) * sin(seconds * QUICK_BEAT + index);
  let slow = sin(seconds * SLOW_RATE + index * SLOW_STEP);

  STEADY + QUICK * fast + SLOW * slow
}
