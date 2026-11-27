//! One second-order filter running over a stream of samples.

use rules::audio::FilterShape;

use super::biquad_coefficients::BiquadCoefficients;

/// A filter whose frequency moves is worked out again at most once in this many samples:
/// a third of a millisecond at 48 kHz. Web Audio reckons a moving frequency afresh for
/// every sample; over this many the fastest sweep the soundscape makes (thunder's, from
/// 900 Hz to 90 Hz in 2.5 s) moves by under 0.04%, far below what can be heard, and
/// working out the sine and cosine sixteen times less often keeps the mixer cheap.
pub const RETUNE_EVERY: u32 = 16;

/// A biquad filter of one shape and sharpness, with the two samples of memory it keeps,
/// in double precision as Chromium keeps them. Its frequency may be moved while it runs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Biquad {
  /// Which part of the sound passes.
  shape: FilterShape,
  /// Web Audio's Q: decibels for lowpass and highpass, a ratio for bandpass.
  q: f64,
  /// Samples a second.
  sample_rate: f64,
  /// The frequency the coefficients were last worked out for, in hertz.
  frequency: f64,
  /// The coefficients now.
  coefficients: BiquadCoefficients,
  /// Samples since the coefficients were last worked out.
  since_retune: u32,
  /// The first of the two values carried between samples (transposed direct form II).
  carry_1: f64,
  /// The second.
  carry_2: f64,
}

impl Biquad {
  /// A filter of `shape` at `frequency` hertz with sharpness `q`, with nothing yet in its
  /// memory, on a device that plays `sample_rate` samples a second.
  #[must_use]
  pub fn new(shape: FilterShape, frequency: f64, q: f64, sample_rate: f64) -> Self {
    Self {
      shape,
      q,
      sample_rate,
      frequency,
      coefficients: BiquadCoefficients::of(shape, frequency, q, sample_rate),
      since_retune: 0,
      carry_1: 0.0,
      carry_2: 0.0,
    }
  }

  /// The coefficients the filter runs with now.
  #[must_use]
  pub fn coefficients(&self) -> BiquadCoefficients {
    self.coefficients
  }

  /// Moves the filter to `frequency` hertz. The coefficients follow within
  /// [`RETUNE_EVERY`] samples; a frequency that has not changed costs nothing.
  pub fn tune(&mut self, frequency: f64) {
    // Bit for bit: a frequency that is the same number is no change.
    if frequency.to_bits() == self.frequency.to_bits() || self.since_retune < RETUNE_EVERY {
      return;
    }

    self.frequency = frequency;
    self.coefficients = BiquadCoefficients::of(self.shape, frequency, self.q, self.sample_rate);
    self.since_retune = 0;
  }

  /// Filters one sample.
  pub fn process(&mut self, input: f64) -> f64 {
    let BiquadCoefficients { b0, b1, b2, a1, a2 } = self.coefficients;
    let output = b0 * input + self.carry_1;

    self.carry_1 = b1 * input - a1 * output + self.carry_2;
    self.carry_2 = b2 * input - a2 * output;
    self.since_retune = self.since_retune.saturating_add(1);

    output
  }
}
