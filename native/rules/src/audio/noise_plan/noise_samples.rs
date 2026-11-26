//! The loop of white noise every hiss, rush and rumble in the soundscape is made from.

use world::js_number::fround;

/// How long the loop of noise is, in seconds. Same value as `NOISE_SECONDS` in
/// noise-plan.js.
pub const NOISE_SECONDS: f64 = 4.0;

/// A draw from 0 to 1 is stretched by this and dropped by [`SAMPLE_DROP`] to span a
/// sample, -1 to 1. Same value as `SAMPLE_SPAN`.
pub const SAMPLE_SPAN: f64 = 2.0;

/// What a stretched draw is dropped by, so that samples lie evenly about zero. Same value
/// as the `- 1` in `fillNoise`.
const SAMPLE_DROP: f64 = 1.0;

/// How many samples the loop of noise holds on a device that plays `sample_rate` samples
/// a second.
#[must_use]
pub fn noise_length(sample_rate: f64) -> f64 {
  sample_rate * NOISE_SECONDS
}

/// Fills a buffer with white noise: every sample its own draw, spread from -1 up to 1 and
/// kept as the nearest single-precision float, as a `Float32Array` keeps it. `random` is
/// a source of numbers from 0 up to but not 1, as `Math.random` is; one draw is taken per
/// sample, in order.
pub fn fill_noise(samples: &mut [f32], random: &mut impl FnMut() -> f64) {
  for sample in samples {
    *sample = fround(random() * SAMPLE_SPAN - SAMPLE_DROP);
  }
}
