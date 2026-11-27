//! How a stretch of sound's power is spread over frequency.

use std::f64::consts::TAU;

/// How many samples each stretch the spectrum is taken over holds: a power of two, as the
/// fast transform needs, of about a sixth of a second at 48 kHz, which resolves 6 Hz.
pub const SPECTRUM_SAMPLES: usize = 8192;

/// The power of `samples` at each frequency from 0 to half the sample rate, in
/// [`SPECTRUM_SAMPLES`] / 2 + 1 bins `sample_rate / SPECTRUM_SAMPLES` hertz apart,
/// averaged over every whole stretch of [`SPECTRUM_SAMPLES`] in them, each shaped by a
/// Hann window so that a strong tone does not smear into its neighbours (Welch's method).
/// The bins' sum is in proportion to the sound's power; only their shares are used. Empty
/// when there is less than one stretch.
#[must_use]
pub fn power_spectrum(samples: &[f64]) -> Vec<f64> {
  let size = SPECTRUM_SAMPLES;
  let mut sum = vec![0.0; size / 2 + 1];
  let window: Vec<f64> = (0..size)
    .map(|index| 0.5 - 0.5 * (TAU * whole(index) / whole(size)).cos())
    .collect();
  let mut stretches = 0.0;

  for stretch in samples.chunks_exact(size) {
    let mut real: Vec<f64> = stretch.iter().zip(&window).map(|(s, w)| s * w).collect();
    let mut imaginary = vec![0.0; size];

    transform(&mut real, &mut imaginary);

    for (bin, power) in sum.iter_mut().enumerate() {
      *power += real[bin] * real[bin] + imaginary[bin] * imaginary[bin];
    }

    stretches += 1.0;
  }

  if stretches == 0.0 {
    return Vec::new();
  }

  sum.iter().map(|power| power / stretches).collect()
}

/// A count as a number, exactly: every count here is far below 2^53.
fn whole(count: usize) -> f64 {
  #[expect(
    clippy::cast_precision_loss,
    reason = "counts of a few thousand samples are exact in a double"
  )]
  let number = count as f64;

  number
}

/// The discrete Fourier transform of `real` + i `imaginary`, in place, by the iterative
/// radix-2 Cooley-Tukey method. Both are the same length, a power of two.
fn transform(real: &mut [f64], imaginary: &mut [f64]) {
  let size = real.len().min(imaginary.len());
  let bits = size.trailing_zeros();

  // Put the samples in bit-reversed order.
  for index in 0..size {
    let reversed = index.reverse_bits() >> (usize::BITS - bits);

    if reversed > index {
      real.swap(index, reversed);
      imaginary.swap(index, reversed);
    }
  }

  let mut span = 2;

  while span <= size {
    let angle = -TAU / whole(span);

    for start in (0..size).step_by(span) {
      for offset in 0..span / 2 {
        let (sine, cosine) = (angle * whole(offset)).sin_cos();
        let (even, odd) = (start + offset, start + offset + span / 2);
        let turned_real = real[odd] * cosine - imaginary[odd] * sine;
        let turned_imaginary = real[odd] * sine + imaginary[odd] * cosine;

        real[odd] = real[even] - turned_real;
        imaginary[odd] = imaginary[even] - turned_imaginary;
        real[even] += turned_real;
        imaginary[even] += turned_imaginary;
      }
    }

    span *= 2;
  }
}
