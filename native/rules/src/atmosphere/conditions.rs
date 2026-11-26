//! The weather, as the measures everything else reads.

/// The weather at one moment. Mirrors `Conditions` in `renderer/weather/weather.js`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Conditions {
  /// How much of the sky cloud hides, 0–1.
  pub cover: f64,
  /// How overcast the light and sky are, 0–1.
  pub gray: f64,
  /// Sunlight, as a share of a clear day.
  pub sun: f64,
  /// Sky light, as a share of a clear day.
  pub ambient: f64,
  /// How far you can see, as a share of a clear day.
  pub visibility: f64,
  /// How hard rain or snow is coming down, 0–1.
  pub fall: f64,
  /// How hard the wind is blowing, 0–1.
  pub wind: f64,
  /// How much of a thunderstorm it is, 0–1.
  pub storm: f64,
}

impl Conditions {
  /// A clear day: a little cloud, full sun. Same values as `WEATHER.clear` in weather.js.
  /// The other kinds of weather come with phase 6.
  pub const CLEAR: Self = Self {
    cover: 0.2,
    gray: 0.0,
    sun: 1.0,
    ambient: 1.0,
    visibility: 1.0,
    fall: 0.0,
    wind: 0.2,
    storm: 0.0,
  };
}
