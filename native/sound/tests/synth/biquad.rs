//! Each filter shapes a sine as the Web Audio specification's formulas say it should.

use rules::audio::FilterShape;
use sound::{Biquad, BiquadCoefficients};

use crate::measure::{RATE_HZ, rms, sine};

/// How closely a sine's measured gain through a filter matches the response worked out
/// from its coefficients: the measured RMS over half a second of a steady sine is exact
/// to well under a part in a thousand once the filter has settled (its memory dies away
/// in a few hundredths of a second for every filter here).
const MEASURED_SLACK: f64 = 2e-3;

/// The gain of `shape` at `frequency`, `q`, on a sine of `tone` hertz, measured: the RMS
/// of the second half of a second of it filtered, over that of the sine.
fn measured_gain(shape: FilterShape, frequency: f64, q: f64, tone: f64) -> f64 {
  let input = sine(tone);
  let mut filter = Biquad::new(shape, frequency, q, RATE_HZ);
  let output: Vec<f64> = input.iter().map(|s| filter.process(*s)).collect();
  let half = input.len() / 2;

  rms(&output[half..]) / rms(&input[half..])
}

/// Every filter the soundscape uses: the layers', the footsteps', the crackle's and
/// thunder's, by shape, frequency and Q.
const FILTERS: [(FilterShape, f64, f64); 11] = [
  (FilterShape::Lowpass, 380.0, 0.4),
  (FilterShape::Bandpass, 700.0, 1.2),
  (FilterShape::Highpass, 2400.0, 0.3),
  (FilterShape::Bandpass, 5200.0, 0.8),
  (FilterShape::Lowpass, 520.0, 0.5),
  (FilterShape::Lowpass, 160.0, 1.1),
  (FilterShape::Lowpass, 300.0, 0.5),
  (FilterShape::Bandpass, 1500.0, 2.2),
  (FilterShape::Highpass, 1800.0, 0.4),
  (FilterShape::Bandpass, 2600.0, 3.0),
  (FilterShape::Lowpass, 900.0, 1.0),
];

#[test]
fn every_filter_shapes_a_sine_at_below_and_above_its_frequency_as_its_formula_says() {
  let mut checked = 0;

  for (shape, frequency, q) in FILTERS {
    let coefficients = BiquadCoefficients::of(shape, frequency, q, RATE_HZ);

    for tone in [frequency / 4.0, frequency, frequency * 4.0] {
      let measured = measured_gain(shape, frequency, q, tone);
      let expected = coefficients.gain_at(tone, RATE_HZ);

      assert!(
        (measured - expected).abs() <= MEASURED_SLACK * expected.max(1e-3),
        "{} {frequency} Hz Q {q} on {tone} Hz: measured {measured}, formula {expected}",
        shape.name()
      );
      checked += 1;
    }
  }

  assert_eq!(checked, 33);
}

/// At its own frequency a lowpass or highpass filter peaks at its Q read in decibels, and
/// a bandpass filter passes exactly what it is given: the specification's design.
#[test]
fn at_its_frequency_each_shape_has_the_gain_the_specification_gives_it() {
  for (shape, frequency, q) in FILTERS {
    let gain = BiquadCoefficients::of(shape, frequency, q, RATE_HZ).gain_at(frequency, RATE_HZ);
    let expected = match shape {
      FilterShape::Bandpass => 1.0,
      FilterShape::Lowpass | FilterShape::Highpass => 10f64.powf(q / 20.0),
    };

    assert!(
      (gain - expected).abs() < 1e-9,
      "{} {frequency} Hz Q {q}: {gain}, expected {expected}",
      shape.name()
    );
  }
}

#[test]
fn a_lowpass_passes_the_low_and_stops_the_high_and_a_highpass_the_reverse() {
  let low = |shape| measured_gain(shape, 1000.0, 0.0, 50.0);
  let high = |shape| measured_gain(shape, 1000.0, 0.0, 16000.0);

  assert!(low(FilterShape::Lowpass) > 0.99 && high(FilterShape::Lowpass) < 0.01);
  assert!(low(FilterShape::Highpass) < 0.01 && high(FilterShape::Highpass) > 0.99);
}

/// At either end of the frequencies a filter can have, it is what its formulas tend to.
#[test]
fn at_the_ends_of_its_range_each_filter_is_what_its_formulas_tend_to() {
  let of = |shape, frequency| BiquadCoefficients::of(shape, frequency, 1.0, RATE_HZ);

  assert_eq!(of(FilterShape::Lowpass, 30_000.0), BiquadCoefficients::PASS);
  assert_eq!(of(FilterShape::Lowpass, 0.0), BiquadCoefficients::SILENT);
  assert_eq!(of(FilterShape::Highpass, 0.0), BiquadCoefficients::PASS);
  assert_eq!(
    of(FilterShape::Highpass, 24_000.0),
    BiquadCoefficients::SILENT
  );
  assert_eq!(
    of(FilterShape::Bandpass, 24_000.0),
    BiquadCoefficients::SILENT
  );
  assert_eq!(
    of(FilterShape::Bandpass, f64::NAN),
    BiquadCoefficients::SILENT
  );
  assert_eq!(
    BiquadCoefficients::of(FilterShape::Bandpass, 1000.0, 0.0, RATE_HZ),
    BiquadCoefficients::PASS
  );
}

/// The patter's 5.2 kHz bandpass on a device of 8 kHz is past half its sample rate, and
/// is silent there, as in Web Audio.
#[test]
fn a_filter_past_half_a_slow_device_s_sample_rate_is_held_there() {
  assert_eq!(
    BiquadCoefficients::of(FilterShape::Bandpass, 5200.0, 0.8, 8000.0),
    BiquadCoefficients::SILENT
  );
}

#[test]
fn a_tuned_filter_takes_its_new_frequency_within_its_retune_interval() {
  let mut filter = Biquad::new(FilterShape::Lowpass, 900.0, 1.0, RATE_HZ);

  for _ in 0..sound::RETUNE_EVERY {
    filter.process(0.0);
  }

  filter.tune(90.0);

  assert_eq!(
    filter.coefficients(),
    BiquadCoefficients::of(FilterShape::Lowpass, 90.0, 1.0, RATE_HZ)
  );
}
