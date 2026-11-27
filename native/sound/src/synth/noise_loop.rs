//! The loop of white noise every hiss, rush and rumble of the soundscape is made from.

use rules::audio::{fill_noise, noise_length};

/// A few seconds of white noise, made once by the rules' [`fill_noise`] and only read
/// afterwards: `createNoiseBuffer` in `renderer/audio/noise.js`. Every layer, burst and
/// roll of thunder plays out of this one loop, each from its own place and at its own
/// speed, as in the browser. Web Audio's other noises (pink, brown) are not needed: the
/// browser makes everything from this white noise, shaped by filters.
#[derive(Debug, Clone, PartialEq)]
pub struct NoiseLoop {
  /// The samples, -1 to 1.
  samples: Box<[f32]>,
  /// Samples a second.
  sample_rate: f64,
}

impl NoiseLoop {
  /// Makes the loop for a device that plays `sample_rate` samples a second, as long as
  /// the rules' [`noise_length`] says, taking one draw from `random` for each sample.
  /// This allocates: it is done before the sound starts, never on the audio thread.
  pub fn new(sample_rate: u32, random: &mut impl FnMut() -> f64) -> Self {
    let rate = f64::from(sample_rate);
    // The length is a whole number of samples: a whole number of seconds at a whole
    // number of samples a second.
    #[expect(
      clippy::cast_possible_truncation,
      clippy::cast_sign_loss,
      reason = "a whole, positive count of samples well inside usize"
    )]
    let length = noise_length(rate).max(1.0) as usize;
    let mut samples = vec![0.0; length].into_boxed_slice();

    fill_noise(&mut samples, random);

    Self {
      samples,
      sample_rate: rate,
    }
  }

  /// How many samples the loop holds.
  #[must_use]
  pub fn len(&self) -> usize {
    self.samples.len()
  }

  /// Whether the loop holds no samples. It never does: it holds at least one.
  #[must_use]
  pub fn is_empty(&self) -> bool {
    self.samples.is_empty()
  }

  /// Samples a second the loop was made for.
  #[must_use]
  pub fn sample_rate(&self) -> f64 {
    self.sample_rate
  }

  /// The sample at `index`, or silence past the end.
  #[must_use]
  pub fn sample(&self, index: usize) -> f64 {
    self.samples.get(index).copied().map_or(0.0, f64::from)
  }
}
