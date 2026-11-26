//! The continuous layers of the soundscape.

use super::layer_filter::LayerFilter;
use crate::audio::filter_shape::FilterShape;

/// The wind's filter: a low rush. Same values as `LAYERS.wind` in soundscape-levels.js.
const WIND: LayerFilter = LayerFilter {
  filter: FilterShape::Lowpass,
  frequency: 380.0,
  q: 0.4,
};

/// The gusts' filter: a band above the wind's rush. Same values as `LAYERS.gust`.
const GUST: LayerFilter = LayerFilter {
  filter: FilterShape::Bandpass,
  frequency: 700.0,
  q: 1.2,
};

/// The rain's filter: a hiss. Same values as `LAYERS.rain`.
const RAIN: LayerFilter = LayerFilter {
  filter: FilterShape::Highpass,
  frequency: 2400.0,
  q: 0.3,
};

/// The patter's filter: a band of drops. Same values as `LAYERS.patter`.
const PATTER: LayerFilter = LayerFilter {
  filter: FilterShape::Bandpass,
  frequency: 5200.0,
  q: 0.8,
};

/// The surf's filter: a low wash. Same values as `LAYERS.surf`.
const SURF: LayerFilter = LayerFilter {
  filter: FilterShape::Lowpass,
  frequency: 520.0,
  q: 0.5,
};

/// The filter of the rumble under water. Same values as `LAYERS.deep`.
const DEEP: LayerFilter = LayerFilter {
  filter: FilterShape::Lowpass,
  frequency: 160.0,
  q: 1.1,
};

/// The fire's filter: a low roar. Same values as `LAYERS.fire`.
const FIRE: LayerFilter = LayerFilter {
  filter: FilterShape::Lowpass,
  frequency: 300.0,
  q: 0.5,
};

/// One continuous layer of the soundscape: the loop of noise through one filter. The
/// keys of `LAYERS` in soundscape-levels.js.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
  /// The wind's rush.
  Wind,
  /// The gusts above it.
  Gust,
  /// The hiss of rain.
  Rain,
  /// The patter of drops.
  Patter,
  /// The wash of surf.
  Surf,
  /// The rumble of being under water.
  Deep,
  /// The roar of a fire.
  Fire,
}

impl Layer {
  /// Every layer, in the order they are started: each takes one draw for its speed as it
  /// starts, so the order is part of the rule.
  pub const ALL: [Self; 7] = [
    Self::Wind,
    Self::Gust,
    Self::Rain,
    Self::Patter,
    Self::Surf,
    Self::Deep,
    Self::Fire,
  ];

  /// The name the JavaScript knows the layer by.
  #[must_use]
  pub fn name(self) -> &'static str {
    match self {
      Self::Wind => "wind",
      Self::Gust => "gust",
      Self::Rain => "rain",
      Self::Patter => "patter",
      Self::Surf => "surf",
      Self::Deep => "deep",
      Self::Fire => "fire",
    }
  }

  /// The filter the layer is heard through.
  #[must_use]
  pub fn filter(self) -> LayerFilter {
    match self {
      Self::Wind => WIND,
      Self::Gust => GUST,
      Self::Rain => RAIN,
      Self::Patter => PATTER,
      Self::Surf => SURF,
      Self::Deep => DEEP,
      Self::Fire => FIRE,
    }
  }
}
