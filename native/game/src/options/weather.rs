//! The kinds of weather.

/// A kind of weather. The same five as `WEATHER` in `renderer/weather/weather.js`, in the
/// same order.
///
/// Phase 1 draws none of them: the choice is read and checked so that screenshot commands
/// keep working once weather is drawn (phase 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weather {
  /// A little cloud, full sun.
  Clear,
  /// Mostly overcast, no rain.
  Cloudy,
  /// Overcast and raining.
  Rain,
  /// A thunderstorm.
  Storm,
  /// Fog.
  Fog,
}

impl Weather {
  /// Every kind with the name the command line and the browser version use for it.
  pub const NAMES: [(&'static str, Self); 5] = [
    ("clear", Self::Clear),
    ("cloudy", Self::Cloudy),
    ("rain", Self::Rain),
    ("storm", Self::Storm),
    ("fog", Self::Fog),
  ];

  /// The weather of this name, or `None` if there is no such kind.
  #[must_use]
  pub fn named(name: &str) -> Option<Self> {
    Self::NAMES
      .iter()
      .find(|(known, _)| *known == name)
      .map(|(_, weather)| *weather)
  }
}
