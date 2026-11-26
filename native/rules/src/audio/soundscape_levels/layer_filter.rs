//! The filter one continuous layer of noise is heard through.

use crate::audio::filter_shape::FilterShape;

/// The filter of one layer: an entry of `LAYERS` in soundscape-levels.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayerFilter {
  /// Filter shape.
  pub filter: FilterShape,
  /// Filter frequency, in hertz.
  pub frequency: f64,
  /// Filter sharpness (Web Audio's Q).
  pub q: f64,
}
