//! How one continuous layer of filtered noise is set up.

use crate::audio::filter_shape::FilterShape;

/// How sharp a layer's filter is where none is asked for (Web Audio's Q). Same value as
/// `LAYER_Q` in noise-plan.js.
pub const LAYER_Q: f64 = 0.7;

/// A layer plays the loop at between this and this plus [`LAYER_RATE_RANGE`] times its
/// recorded speed, so that no two layers repeat together. Same value as `LAYER_RATE`.
pub const LAYER_RATE: f64 = 0.8;

/// See [`LAYER_RATE`]. Same value as `LAYER_RATE_RANGE`.
pub const LAYER_RATE_RANGE: f64 = 0.4;

/// How fast a layer's loudness and filter frequency close on what they are set to: in
/// this many seconds they cover all but 1/e (37%) of the gap. It is the time constant of
/// [`crate::audio::eased_toward`]. Same value as `LAYER_EASE_SECONDS`.
pub const LAYER_EASE_SECONDS: f64 = 0.4;

/// One continuous layer of filtered noise as it starts. It starts silent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayerPlan {
  /// Filter shape.
  pub filter: FilterShape,
  /// Filter frequency, in hertz.
  pub frequency: f64,
  /// Filter sharpness.
  pub q: f64,
  /// How fast the loop plays, as a multiple of its recorded speed.
  pub rate: f64,
}

/// Works out how one continuous layer of filtered noise is set up: its filter's shape,
/// its frequency in hertz and its sharpness, [`LAYER_Q`] where `q` is `None`. `random` is
/// a source of numbers from 0 up to but not 1, as `Math.random` is; one draw is taken.
pub fn layer_plan(
  filter: FilterShape,
  frequency: f64,
  q: Option<f64>,
  random: &mut impl FnMut() -> f64,
) -> LayerPlan {
  LayerPlan {
    filter,
    frequency,
    q: q.unwrap_or(LAYER_Q),
    rate: LAYER_RATE + random() * LAYER_RATE_RANGE,
  }
}
