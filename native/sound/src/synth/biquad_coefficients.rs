//! The coefficients of one second-order filter, by the formulas of Web Audio's
//! `BiquadFilterNode`.

use std::f64::consts::PI;

use rules::audio::FilterShape;

/// A gain in decibels is turned into a ratio by raising ten to it over this: the Web Audio
/// specification's `10^(Q/20)` for the Q of a lowpass or highpass filter, which it reads in
/// decibels.
const DECIBELS_PER_DECADE: f64 = 20.0;

/// The coefficients of a biquad filter, divided through by `a0` so that
/// `y[n] = b0 x[n] + b1 x[n-1] + b2 x[n-2] - a1 y[n-1] - a2 y[n-2]`.
///
/// Worked out as the Web Audio specification's "Filters characteristics" for
/// `BiquadFilterNode` gives them, which follows Robert Bristow-Johnson's Audio EQ Cookbook,
/// with two readings of its own: the Q of a lowpass and a highpass filter is in decibels
/// (`alpha = sin(w0) / (2 * 10^(Q/20))`), so that it is the height of the filter's peak at
/// its frequency, while a bandpass filter's Q is the plain ratio (`alpha = sin(w0) / (2Q)`);
/// and a frequency is held between 0 and half the sample rate. At either end of that range,
/// and for a bandpass Q of 0 or less, the formulas divide by zero or go flat, and the
/// filter is what they tend to there, as Chromium's `Biquad::SetLowpassParams` and its
/// siblings make it: a lowpass passes everything at half the sample rate and nothing at 0,
/// a highpass the reverse, and a bandpass nothing at either end and everything at Q 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BiquadCoefficients {
  /// Weight of this input sample.
  pub b0: f64,
  /// Weight of the input sample before.
  pub b1: f64,
  /// Weight of the input sample two before.
  pub b2: f64,
  /// Weight of the output sample before, subtracted.
  pub a1: f64,
  /// Weight of the output sample two before, subtracted.
  pub a2: f64,
}

impl BiquadCoefficients {
  /// A filter that lets everything through unchanged.
  pub const PASS: Self = Self {
    b0: 1.0,
    b1: 0.0,
    b2: 0.0,
    a1: 0.0,
    a2: 0.0,
  };

  /// A filter that lets nothing through.
  pub const SILENT: Self = Self {
    b0: 0.0,
    b1: 0.0,
    b2: 0.0,
    a1: 0.0,
    a2: 0.0,
  };

  /// The filter of this `shape` at `frequency` hertz with sharpness `q` (Web Audio's Q:
  /// decibels for lowpass and highpass, a ratio for bandpass), on a device that plays
  /// `sample_rate` samples a second.
  #[must_use]
  pub fn of(shape: FilterShape, frequency: f64, q: f64, sample_rate: f64) -> Self {
    let nyquist = sample_rate / 2.0;
    // Held within 0 to half the sample rate, as the specification clamps `frequency`; a
    // frequency that is not a number is taken as 0.
    let share = if frequency.is_nan() {
      0.0
    } else {
      frequency.clamp(0.0, nyquist) / nyquist
    };
    let at_an_end = share <= 0.0 || share >= 1.0;

    match shape {
      FilterShape::Lowpass if at_an_end => {
        if share >= 1.0 {
          Self::PASS
        } else {
          Self::SILENT
        }
      }
      FilterShape::Highpass if at_an_end => {
        if share <= 0.0 {
          Self::PASS
        } else {
          Self::SILENT
        }
      }
      FilterShape::Bandpass if at_an_end => Self::SILENT,
      FilterShape::Bandpass if q <= 0.0 => Self::PASS,
      _ => Self::within(shape, share * PI, q),
    }
  }

  /// The cookbook's formulas for a frequency strictly between 0 and half the sample rate,
  /// given as `w0`, radians a sample.
  fn within(shape: FilterShape, w0: f64, q: f64) -> Self {
    let (sine, cosine) = w0.sin_cos();

    let (b0, b1, b2, a0, a1, a2) = match shape {
      FilterShape::Lowpass => {
        let alpha = sine / (2.0 * 10f64.powf(q / DECIBELS_PER_DECADE));
        let b1 = 1.0 - cosine;

        (
          b1 / 2.0,
          b1,
          b1 / 2.0,
          1.0 + alpha,
          -2.0 * cosine,
          1.0 - alpha,
        )
      }
      FilterShape::Highpass => {
        let alpha = sine / (2.0 * 10f64.powf(q / DECIBELS_PER_DECADE));
        let b0 = f64::midpoint(1.0, cosine);

        (
          b0,
          -(1.0 + cosine),
          b0,
          1.0 + alpha,
          -2.0 * cosine,
          1.0 - alpha,
        )
      }
      FilterShape::Bandpass => {
        let alpha = sine / (2.0 * q);

        (alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cosine, 1.0 - alpha)
      }
    };

    Self {
      b0: b0 / a0,
      b1: b1 / a0,
      b2: b2 / a0,
      a1: a1 / a0,
      a2: a2 / a0,
    }
  }

  /// How much the filter scales a steady sine wave of `frequency` hertz, on a device that
  /// plays `sample_rate` samples a second: the magnitude of its response there, from the
  /// coefficients. What the tests measure the filter against.
  #[must_use]
  pub fn gain_at(&self, frequency: f64, sample_rate: f64) -> f64 {
    let w = 2.0 * PI * frequency / sample_rate;
    // The response is (b0 + b1 z^-1 + b2 z^-2) / (1 + a1 z^-1 + a2 z^-2) at z = e^{jw}.
    let (s1, c1) = w.sin_cos();
    let (s2, c2) = (2.0 * w).sin_cos();
    let top = (
      self.b0 + self.b1 * c1 + self.b2 * c2,
      -(self.b1 * s1 + self.b2 * s2),
    );
    let bottom = (
      1.0 + self.a1 * c1 + self.a2 * c2,
      -(self.a1 * s1 + self.a2 * s2),
    );

    (top.0.hypot(top.1)) / (bottom.0.hypot(bottom.1))
  }
}
