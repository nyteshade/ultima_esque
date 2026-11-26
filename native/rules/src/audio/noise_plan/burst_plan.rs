//! One short burst of filtered noise, worked out: a footfall, a crackle, a splash.

use super::burst_shape::BurstShape;
use crate::audio::filter_shape::FilterShape;

/// How sharp a burst's filter is where its shape names none (Web Audio's Q). Same value
/// as `BURST_Q` in noise-plan.js.
pub const BURST_Q: f64 = 0.8;

/// A burst's filter is tuned to between this and this plus [`BURST_TUNE_RANGE`] times its
/// shape's frequency, so that no two footfalls sound the same. Same value as
/// `BURST_TUNE`.
pub const BURST_TUNE: f64 = 0.85;

/// See [`BURST_TUNE`]. Same value as `BURST_TUNE_RANGE`.
pub const BURST_TUNE_RANGE: f64 = 0.3;

/// The loudness a burst has died away to at its end, 0–1. Never 0: the fall is
/// exponential. Same value as `BURST_END_LEVEL`.
pub const BURST_END_LEVEL: f64 = 0.0005;

/// A burst starts up to this many seconds into the loop of noise. Same value as
/// `BURST_START_RANGE`.
pub const BURST_START_RANGE: f64 = 3.0;

/// The noise of a burst plays on this long after its loudness has died away, in seconds.
/// Same value as `BURST_TAIL_SECONDS`.
pub const BURST_TAIL_SECONDS: f64 = 0.02;

/// One short burst of filtered noise, ready to play.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BurstPlan {
  /// Filter shape.
  pub filter: FilterShape,
  /// Filter frequency, in hertz.
  pub frequency: f64,
  /// Filter sharpness.
  pub q: f64,
  /// Loudness at the start, 0–1.
  pub level: f64,
  /// How long the loudness takes to fall, exponentially, to [`BURST_END_LEVEL`], in
  /// seconds.
  pub seconds: f64,
  /// How far into the loop of noise the burst starts, in seconds.
  pub offset: f64,
  /// How long the noise plays, in seconds.
  pub duration: f64,
}

/// Works out one short burst of filtered noise from its shape. `random` is a source of
/// numbers from 0 up to but not 1, as `Math.random` is; two draws are taken: the tuning,
/// then where in the loop the burst starts.
pub fn burst_plan(shape: &BurstShape, random: &mut impl FnMut() -> f64) -> BurstPlan {
  let frequency = shape.frequency * (BURST_TUNE + random() * BURST_TUNE_RANGE);

  BurstPlan {
    filter: shape.filter,
    frequency,
    q: shape.q.unwrap_or(BURST_Q),
    level: shape.level,
    seconds: shape.seconds,
    offset: random() * BURST_START_RANGE,
    duration: shape.seconds + BURST_TAIL_SECONDS,
  }
}
