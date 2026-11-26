//! What an audio device does between the figures it is handed: how a level eases toward a
//! new one, and the two shapes of ramp an envelope is drawn with. Mirrors
//! `renderer/audio/automation.js`, which writes out what Web Audio's `setTargetAtTime`,
//! `linearRampToValueAtTime` and `exponentialRampToValueAtTime` do in the browser.
//!
//! Nothing in the browser version calls the JavaScript, since Web Audio runs these curves
//! itself. They are here for the native game's mixer, which has no Web Audio: every level
//! the other audio rules hand over (`LAYER_EASE_SECONDS` and `MUTE_EASE_SECONDS` to ease
//! by, the attack and fade of a burst, a call and a roll of thunder to ramp by) names one
//! of these three curves, and the mixer runs it by calling the function here.

use world::js_number::{exp, pow};

/// Where a value is, `seconds` after it was set easing from `from` toward `target`. The
/// gap closes by 1/e (to 37%) every `time_constant` seconds, and easing in two steps
/// comes to the same place as easing once over both. With a time constant of 0 the value
/// is the target at once.
#[must_use]
pub fn eased_toward(from: f64, target: f64, seconds: f64, time_constant: f64) -> f64 {
  if time_constant == 0.0 {
    return target;
  }

  target + (from - target) * exp(-seconds / time_constant)
}

/// Where a value is along a straight ramp from `from` to `to`, when `share` of the ramp's
/// time has passed, 0–1.
#[must_use]
pub fn linear_ramp(from: f64, to: f64, share: f64) -> f64 {
  from + (to - from) * share
}

/// Where a value is along a ramp from `from` to `to` that changes by equal ratios in
/// equal times, when `share` of the ramp's time has passed, 0–1. Such a ramp cannot leave
/// zero or cross it: from zero, or between values of opposite sign, it stays where it
/// started.
#[must_use]
pub fn exponential_ramp(from: f64, to: f64, share: f64) -> f64 {
  if from == 0.0 || from * to < 0.0 {
    return from;
  }

  from * pow(to / from, share)
}
