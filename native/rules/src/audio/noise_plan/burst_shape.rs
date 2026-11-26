//! What a short burst of noise is asked to be.

use crate::audio::filter_shape::FilterShape;

/// The tone, loudness and length of a short burst of filtered noise, before the chances
/// of one burst are drawn. `BurstShape` in noise-plan.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BurstShape {
  /// Filter shape.
  pub filter: FilterShape,
  /// Filter frequency, in hertz, before it is tuned.
  pub frequency: f64,
  /// Filter sharpness, where the shape names one.
  pub q: Option<f64>,
  /// Loudness at the start, 0–1.
  pub level: f64,
  /// How long the loudness takes to die away, in seconds.
  pub seconds: f64,
}
