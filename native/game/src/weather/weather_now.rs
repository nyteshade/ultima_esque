//! What the weather is doing at one moment, as the light and the haze ask it.

use rules::atmosphere::Conditions;

/// The weather of one frame as the light and the haze read it: its conditions and how
/// bright lightning is. The one [`crate::WeatherRun`] of a run gives it each frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeatherNow {
  /// The weather's measures (`rules::weather::Weather::conditions`).
  pub conditions: Conditions,
  /// How bright a flash of lightning is right now, 0–1 (`rules::weather::Flash`).
  pub flash: f64,
}

impl WeatherNow {
  /// A clear day with no lightning: what a frame with no weather of its own is drawn
  /// under.
  pub const CLEAR: Self = Self {
    conditions: Conditions::CLEAR,
    flash: 0.0,
  };
}
