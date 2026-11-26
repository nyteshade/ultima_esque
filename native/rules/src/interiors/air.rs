//! The part of the sky and weather that the rules read.

/// What `small_talk` reads of the sky and weather. The JavaScript passes the whole `Air`
/// of `renderer/atmosphere.js`; these are the three figures of it the rule looks at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Air {
  /// How hard rain or snow is falling, 0–1. `air.conditions.fall` in the JavaScript.
  pub fall: f64,
  /// How much daylight there is, 0–1. `air.light.day` in the JavaScript.
  pub day: f64,
  /// The hour of the day, 0–24. `air.light.hour` in the JavaScript.
  pub hour: f64,
}
