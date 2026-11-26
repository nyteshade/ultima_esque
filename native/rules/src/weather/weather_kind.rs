//! The kinds of weather and what each settles to. Mirrors `WEATHER` in
//! `renderer/weather/weather.js`.

use crate::atmosphere::Conditions;

/// A kind of weather, in the order the browser version's T key steps through them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherKind {
  /// A little cloud and full sun.
  Clear,
  /// Broken cloud that takes half the sun.
  Cloudy,
  /// A solid gray sky and steady rain.
  Rain,
  /// Rain at its hardest, a full wind, and lightning.
  Storm,
  /// Still air that hides everything past a short walk.
  Fog,
}

/// What a cloudy day settles to. Same values as `WEATHER.cloudy`.
const CLOUDY: Conditions = Conditions {
  cover: 0.8,
  gray: 0.55,
  sun: 0.55,
  ambient: 0.9,
  visibility: 0.85,
  fall: 0.0,
  wind: 0.45,
  storm: 0.0,
};

/// What rain settles to. Same values as `WEATHER.rain`.
const RAIN: Conditions = Conditions {
  cover: 1.0,
  gray: 0.92,
  sun: 0.28,
  ambient: 0.72,
  visibility: 0.45,
  fall: 0.7,
  wind: 0.55,
  storm: 0.0,
};

/// What a storm settles to. Same values as `WEATHER.storm`.
const STORM: Conditions = Conditions {
  cover: 1.0,
  gray: 1.0,
  sun: 0.14,
  ambient: 0.55,
  visibility: 0.3,
  fall: 1.0,
  wind: 1.0,
  storm: 1.0,
};

/// What fog settles to. Same values as `WEATHER.fog`.
const FOG: Conditions = Conditions {
  cover: 0.6,
  gray: 0.97,
  sun: 0.45,
  ambient: 0.9,
  visibility: 0.12,
  fall: 0.0,
  wind: 0.05,
  storm: 0.0,
};

impl WeatherKind {
  /// Every kind, in the order of `WEATHER` in weather.js.
  pub const ALL: [Self; 5] = [
    Self::Clear,
    Self::Cloudy,
    Self::Rain,
    Self::Storm,
    Self::Fog,
  ];

  /// What the weather settles to when it stays this kind, in country that gets its rain.
  #[must_use]
  pub const fn conditions(self) -> Conditions {
    match self {
      Self::Clear => Conditions::CLEAR,
      Self::Cloudy => CLOUDY,
      Self::Rain => RAIN,
      Self::Storm => STORM,
      Self::Fog => FOG,
    }
  }

  /// The kind's name, as weather.js keys it.
  #[must_use]
  pub const fn name(self) -> &'static str {
    match self {
      Self::Clear => "clear",
      Self::Cloudy => "cloudy",
      Self::Rain => "rain",
      Self::Storm => "storm",
      Self::Fog => "fog",
    }
  }

  /// The kind that follows this one when the next weather is asked for; fog comes round
  /// to clear.
  #[must_use]
  pub const fn following(self) -> Self {
    match self {
      Self::Clear => Self::Cloudy,
      Self::Cloudy => Self::Rain,
      Self::Rain => Self::Storm,
      Self::Storm => Self::Fog,
      Self::Fog => Self::Clear,
    }
  }
}
