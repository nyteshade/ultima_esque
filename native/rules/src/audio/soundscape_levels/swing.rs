//! The slow rise and fall of the surf and of the gusts.

use world::js_number::sin;

/// The surf swells about this share of its level. Same value as `SWELL_MEAN` in
/// soundscape-levels.js.
pub const SWELL_MEAN: f64 = 0.6;

/// How far the swell rises above and falls below [`SWELL_MEAN`]. Same value as
/// `SWELL_DEPTH`.
pub const SWELL_DEPTH: f64 = 0.4;

/// The swell is two slow waves multiplied, so that it never quite repeats: the rate of
/// the first, in radians per second. Same value as `SWELL_RATE`.
pub const SWELL_RATE: f64 = 0.5;

/// The rate of the swell's second wave, in radians per second. Same value as
/// `SWELL_DRIFT_RATE`.
pub const SWELL_DRIFT_RATE: f64 = 0.13;

/// How fast the gusts come and go, in radians per second. Same value as `GUST_RATE`.
pub const GUST_RATE: f64 = 0.31;

/// The gusts swing about this share of their level, and by as much either way, so from
/// nothing to all of it. Same value as the two `0.5`s in `gustSwing`.
const GUST_MEAN: f64 = 0.5;

/// How high the surf's swell stands when the audio clock reads `seconds`: what the surf's
/// level is multiplied by, 0.2–1.
#[must_use]
pub fn sea_swell(seconds: f64) -> f64 {
  SWELL_MEAN + SWELL_DEPTH * sin(seconds * SWELL_RATE) * sin(seconds * SWELL_DRIFT_RATE)
}

/// How far into a gust the wind is when the audio clock reads `seconds`: what the gusts'
/// level is multiplied by, 0–1.
#[must_use]
pub fn gust_swing(seconds: f64) -> f64 {
  GUST_MEAN + GUST_MEAN * sin(seconds * GUST_RATE)
}
