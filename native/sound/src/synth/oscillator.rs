//! A tone of one wave shape, at a pitch that may move while it plays.

use std::f64::consts::{PI, TAU};

use rules::audio::Wave;

/// The most harmonics a triangle wave is built from. Its odd harmonics fall as the
/// square of their number, so the 31st, the last of these, is at 1/961 of the first:
/// 60 dB down, where nothing more can be heard over the tone itself.
const TRIANGLE_HARMONICS: u32 = 31;

/// What the sawtooth is scaled by, to be as loud as Web Audio's. Web Audio builds its
/// sawtooth from harmonics and then scales the wave so that its peak is 1; a sawtooth so
/// built overshoots each jump by the Wilbraham-Gibbs share, so its peak is `2 Si(pi) / pi`
/// = 1.17898 of the ramp's and the ramp is scaled to 1/1.17898 of full scale. The polyBLEP
/// ramp here has no overshoot, so it is scaled by the same to match: measured against
/// Chromium's offline context, a frog's pulse then reads within 0.1 dB of the browser's.
const SAWTOOTH_SCALE: f64 = 1.0 / 1.178_979_744_472_167;

/// What the sum of a triangle wave's harmonics is scaled by: the `8/pi^2` of its Fourier
/// series, which makes the full sum peak at 1.
const TRIANGLE_SCALE: f64 = 8.0 / (PI * PI);

/// A tone, which Web Audio's `OscillatorNode` makes. The three waves the wildlife calls
/// use (`Wave`) start where the Web Audio specification's Fourier series start them: at 0,
/// rising.
///
/// Web Audio builds every wave but the sine from harmonics below half the sample rate, so
/// that none folds back as a false, lower tone (aliasing). The same is done here: the
/// triangle is summed from its odd harmonics below half the sample rate, up to
/// [`TRIANGLE_HARMONICS`]; the sawtooth is the plain ramp with its jump smoothed over one
/// sample on either side (a "polyBLEP", Valimaki and Huovilainen 2007), which takes out
/// most of what would fold back for a fraction of the cost. Web Audio also scales each
/// built wave so that its peak is exactly 1, which for the sawtooth is the overshoot at
/// its jump: the sawtooth here is scaled as Web Audio's is ([`SAWTOOTH_SCALE`]); the sine
/// and the triangle, which do not overshoot, peak at 1 up to the small ripple the band
/// limit leaves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oscillator {
  /// The wave's shape.
  wave: Wave,
  /// How far through its cycle the wave is, 0 up to 1.
  phase: f64,
  /// Samples a second.
  sample_rate: f64,
}

impl Oscillator {
  /// A tone of `wave`, at the start of its cycle, on a device that plays `sample_rate`
  /// samples a second.
  #[must_use]
  pub fn new(wave: Wave, sample_rate: f64) -> Self {
    Self {
      wave,
      phase: 0.0,
      sample_rate,
    }
  }

  /// The next sample of the tone, -1 to 1, at a pitch of `frequency` hertz for this
  /// sample.
  pub fn next(&mut self, frequency: f64) -> f64 {
    let step = frequency / self.sample_rate;
    let phase = self.phase;
    let value = match self.wave {
      Wave::Sine => (TAU * phase).sin(),
      Wave::Triangle => self.triangle(phase, frequency),
      Wave::Sawtooth => SAWTOOTH_SCALE * sawtooth(phase, step),
    };

    self.phase = (phase + step).rem_euclid(1.0);

    value
  }

  /// The triangle at `phase`, summed from its odd harmonics below half the sample rate:
  /// `8/pi^2 * sum of (-1)^k sin((2k+1) x) / (2k+1)^2`.
  fn triangle(&self, phase: f64, frequency: f64) -> f64 {
    let nyquist = self.sample_rate / 2.0;
    let angle = TAU * phase;
    let mut sum = 0.0;
    let mut sign = 1.0;
    let mut harmonic = 1_u32;

    while harmonic <= TRIANGLE_HARMONICS && f64::from(harmonic) * frequency < nyquist {
      let n = f64::from(harmonic);

      sum += sign * (n * angle).sin() / (n * n);
      sign = -sign;
      harmonic += 2;
    }

    TRIANGLE_SCALE * sum
  }
}

/// The sawtooth at `phase`, `step` of a cycle a sample: a ramp from 0 up to 1 at half a
/// cycle, a jump to -1, and back up to 0, as Web Audio's series for it, `2/pi * sum of
/// (-1)^(n+1) sin(n x) / n`, has it; the jump smoothed over the samples either side.
fn sawtooth(phase: f64, step: f64) -> f64 {
  // The ramp is 2 * (phase - 0.5) shifted by half a cycle, so that it starts at 0.
  let shifted = (phase + 0.5).rem_euclid(1.0);
  let ramp = 2.0 * shifted - 1.0;

  // The ramp falls by 2, from 1 to -1, where `shifted` comes round to 0.
  ramp - blep(shifted, step)
}

/// The polyBLEP correction for a fall of 2 at phase 0, for a wave at `phase` moving `step`
/// of a cycle a sample: the difference between a hard step and one rounded over the
/// sample before and the sample after, -1 just after the fall and 1 just before it, so
/// that both sides meet at the fall's middle.
fn blep(phase: f64, step: f64) -> f64 {
  if step <= 0.0 {
    return 0.0;
  }

  if phase < step {
    let t = phase / step;

    // Just after the jump.
    t + t - t * t - 1.0
  } else if phase > 1.0 - step {
    let t = (phase - 1.0) / step;

    // Just before it.
    t * t + t + t + 1.0
  } else {
    0.0
  }
}
