//! Each wave is at the pitch asked for, counted by its zero crossings, and has its shape.

use rules::audio::Wave;
use sound::Oscillator;

use crate::measure::{RATE, RATE_HZ, count, number, rising_crossings, rms};

/// One second of `wave` at `frequency` hertz.
fn second_of(wave: Wave, frequency: f64) -> Vec<f64> {
  let mut tone = Oscillator::new(wave, RATE_HZ);

  (0..RATE).map(|_| tone.next(frequency)).collect()
}

/// Pitches each wave is checked at: those the wildlife uses (a frog's 170 Hz to a
/// bird's 4.6 kHz and a cricket's 5.1 kHz) and a low one.
const PITCHES: [f64; 5] = [55.0, 170.0, 1000.0, 4600.0, 5100.0];

/// A whole number of cycles in a second rises through zero that many times, give or take
/// the one the second may cut off at either end.
const CROSSINGS_SLACK: usize = 1;

#[test]
fn every_wave_rises_through_zero_once_a_cycle() {
  let mut checked = 0;

  for wave in [Wave::Sine, Wave::Triangle, Wave::Sawtooth] {
    for pitch in PITCHES {
      let crossings = rising_crossings(&second_of(wave, pitch));
      let expected = count(pitch);

      assert!(
        crossings.abs_diff(expected) <= CROSSINGS_SLACK,
        "{} at {pitch} Hz rose through zero {crossings} times in a second, expected {expected}",
        wave.name()
      );
      checked += 1;
    }
  }

  assert_eq!(checked, 15);
}

/// The RMS of a full-scale sine and triangle (1/sqrt 2 and 1/sqrt 3), and of a sawtooth
/// scaled as Web Audio scales its own (1/sqrt 3 of a ramp of 1/1.17898), the band-limited
/// shapes falling short of the ideal by the harmonics left out.
#[test]
fn each_wave_has_the_loudness_of_its_shape() {
  let sine = rms(&second_of(Wave::Sine, 440.0));
  let triangle = rms(&second_of(Wave::Triangle, 440.0));
  let sawtooth = rms(&second_of(Wave::Sawtooth, 440.0));

  assert!((sine - 0.5_f64.sqrt()).abs() < 1e-3, "sine rms {sine}");
  assert!(
    (triangle - (1.0_f64 / 3.0).sqrt()).abs() < 2e-3,
    "triangle rms {triangle}"
  );
  assert!(
    (sawtooth - (1.0_f64 / 3.0).sqrt() / 1.178_979_744).abs() < 1e-2,
    "sawtooth rms {sawtooth}"
  );
}

#[test]
fn every_wave_starts_at_zero_and_rises() {
  for wave in [Wave::Sine, Wave::Triangle, Wave::Sawtooth] {
    let start = second_of(wave, 100.0);

    assert!(
      start[0].abs() < 1e-9,
      "{} starts at {}",
      wave.name(),
      start[0]
    );
    assert!(start[10] > 0.0, "{} does not rise", wave.name());
  }
}

/// A triangle near the top of hearing keeps only the harmonics below half the sample rate,
/// as Web Audio builds it: at 5 kHz on 48 kHz that is the first two, so none folds back.
/// Built naively its fifth harmonic (25 kHz, 1/25 of the first) would fold to 23 kHz and
/// its seventh (35 kHz, 1/49) to 13 kHz, at about a thousandth of its power.
#[test]
fn a_high_triangle_has_no_harmonics_past_half_the_sample_rate() {
  let samples = second_of(Wave::Triangle, 5000.0);
  let spectrum = sound::power_spectrum(&samples);
  let bin_hertz = RATE_HZ / number(sound::SPECTRUM_SAMPLES);
  let total: f64 = spectrum.iter().sum();
  let near = |hertz: f64| -> f64 {
    spectrum
      .iter()
      .enumerate()
      .filter(|(bin, _)| (number(*bin) * bin_hertz - hertz).abs() < 30.0)
      .map(|(_, power)| power)
      .sum()
  };

  // The third harmonic is there, at a ninth of the first's amplitude.
  assert!((near(15_000.0) / near(5000.0) - 1.0 / 81.0).abs() < 1e-3);

  for folded in [23_000.0, 13_000.0] {
    assert!(
      near(folded) / total < 1e-8,
      "{} of the power at {folded} Hz",
      near(folded) / total
    );
  }
}
