//! How loud the mix is, and the figures the whole mix is let out by.

/// How loud the whole mix is let out to the speakers when it is not muted, 0–1. Same
/// value as `MASTER_LEVEL` in soundscape-levels.js.
pub const MASTER_LEVEL: f64 = 0.7;

/// How fast the mix closes on silence or on [`MASTER_LEVEL`] when the mute is toggled:
/// the time constant of [`crate::audio::eased_toward`], in seconds. Same value as
/// `MUTE_EASE_SECONDS`.
pub const MUTE_EASE_SECONDS: f64 = 0.1;

/// How many of the latest samples of the mix its loudness is measured over. Same value as
/// `METER_SAMPLES`.
pub const METER_SAMPLES: usize = 2048;

/// Measures how loud a stretch of sound is: the root-mean-square amplitude of its
/// samples, each -1 to 1. Not a number for no samples, as in JavaScript.
#[must_use]
pub fn meter_level(wave: &[f32]) -> f64 {
  let mut sum = 0.0;
  // Counted in a double, as the JavaScript divides by the array's length as a number.
  let mut samples = 0.0;

  for &sample in wave {
    sum += f64::from(sample) * f64::from(sample);
    samples += 1.0;
  }

  (sum / samples).sqrt()
}
