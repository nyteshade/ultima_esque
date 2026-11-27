//! Helpers the tests measure with.

/// The sample rate the tests run at: the common rate of modern devices.
pub(crate) const RATE: u32 = 48_000;

/// [`RATE`] as a number.
pub(crate) const RATE_HZ: f64 = 48_000.0;

/// A source of numbers from 0 up to but not 1 from the rules' own generator, seeded the
/// same every run.
pub(crate) fn random(seed: u32) -> impl FnMut() -> f64 {
  let mut generator = world::rng::Mulberry32::new(seed);

  move || generator.next_f64()
}

/// How many times `samples` rise through zero: from below it to at or above it.
pub(crate) fn rising_crossings(samples: &[f64]) -> usize {
  samples
    .windows(2)
    .filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0)
    .count()
}

/// The root-mean-square of `samples`.
pub(crate) fn rms(samples: &[f64]) -> f64 {
  (samples.iter().map(|s| s * s).sum::<f64>() / number(samples.len())).sqrt()
}

/// A count as a number: every count in these tests is far below 2^53.
#[expect(
  clippy::cast_precision_loss,
  reason = "counts far below 2^53 are exact"
)]
pub(crate) fn number(count: usize) -> f64 {
  count as f64
}

/// A number of samples, whole and zero or more, as a count.
#[expect(
  clippy::cast_possible_truncation,
  clippy::cast_sign_loss,
  reason = "a whole number of samples, zero or more, far inside usize"
)]
pub(crate) fn count(samples: f64) -> usize {
  samples.max(0.0) as usize
}

/// A sample as single precision, as the mixer hands it over.
#[expect(
  clippy::cast_possible_truncation,
  reason = "a sample within full scale"
)]
pub(crate) fn single(sample: f64) -> f32 {
  sample as f32
}

/// One second of a sine wave of `frequency` hertz and amplitude 1, at [`RATE`].
pub(crate) fn sine(frequency: f64) -> Vec<f64> {
  (0..RATE)
    .map(|index| (std::f64::consts::TAU * frequency * f64::from(index) / RATE_HZ).sin())
    .collect()
}
