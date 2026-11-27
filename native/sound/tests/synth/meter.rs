//! The meter reads a known sound as it should.

use sound::{BAND_TOPS, Measurement};

use crate::measure::{RATE_HZ, sine, single};

/// Stereo frames of a sine of `frequency` hertz at amplitude `level` in both ears.
fn tone(frequency: f64, level: f64) -> Vec<[f32; 2]> {
  sine(frequency)
    .iter()
    .map(|sample| {
      let sample = single(sample * level);

      [sample, sample]
    })
    .collect()
}

#[test]
fn a_sine_reads_its_peak_and_rms_and_lies_in_its_own_band() {
  let level = 0.5;

  for (frequency, band) in [(100.0, 0), (440.0, 1), (2000.0, 2), (9000.0, 3)] {
    let measured = Measurement::of(&tone(frequency, level), RATE_HZ);

    assert!(
      (measured.peak - level).abs() < 1e-3,
      "{frequency} Hz peak {}",
      measured.peak
    );
    assert!(
      (measured.rms - level / 2.0_f64.sqrt()).abs() < 1e-4,
      "{frequency} Hz rms {}",
      measured.rms
    );
    assert!(
      measured.bands[band] / measured.rms > 0.999,
      "{frequency} Hz: {:?} against band {band}",
      measured.bands
    );
  }

  assert_eq!(BAND_TOPS.len(), 3);
}

#[test]
fn silence_reads_as_nothing() {
  let measured = Measurement::of(&vec![[0.0; 2]; 48_000], RATE_HZ);

  assert_eq!(measured.peak, 0.0);
  assert_eq!(measured.rms, 0.0);
  assert_eq!(measured.bands, [0.0; 4]);
  assert_eq!(Measurement::decibels(measured.rms), f64::NEG_INFINITY);
}
