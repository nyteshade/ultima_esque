//! How long each part of the weather and lights step took, in milliseconds.

use std::fmt::Write as _;

/// How long each part of one frame's weather and lights step took, in milliseconds, in the
/// order the parts ran: the weather itself, the chimneys' smoke, the hearths' smoke and the
/// rooms' lights.
///
/// The step is the one that stalled a frame for 297 ms in a town, once in five minutes: a
/// cost paid the first time something is asked for. Naming each part in the long frame's
/// line says which ask it was.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WeatherTimes {
  /// The weather's own step and the light and haze it gives the frame.
  pub weather: f64,
  /// The chimneys' smoke.
  pub chimneys: f64,
  /// The smoke of the fires inside the rooms near the camera.
  pub hearths: f64,
  /// The lamps and the rooms near the camera.
  pub lights: f64,
}

impl WeatherTimes {
  /// The whole of the step, in milliseconds.
  #[must_use]
  pub fn total(&self) -> f64 {
    self.weather + self.chimneys + self.hearths + self.lights
  }

  /// The parts in one line, each named with its time in milliseconds, for a long frame's
  /// log: `weather 0.1 chimneys 0.0 hearths 0.0 lights 296.5`.
  #[must_use]
  pub fn line(&self) -> String {
    let mut text = String::new();

    for (name, milliseconds) in [
      ("weather", self.weather),
      ("chimneys", self.chimneys),
      ("hearths", self.hearths),
      ("lights", self.lights),
    ] {
      let _ = write!(text, " {name} {milliseconds:.1}");
    }

    text.trim_start().to_owned()
  }
}
