//! The timelines and the easing follow the rules' automation curves exactly.

use rules::audio::{
  BIRD_VOICE, CRICKET_VOICE, LAYER_EASE_SECONDS, eased_toward, exponential_ramp, linear_ramp,
};
use sound::{Approach, Eased, Timeline};

use crate::measure::RATE_HZ;

/// A bird's whistle as wildlife.js draws its gain: 0 at the start, a straight rise to the
/// call's level, an exponential fall.
fn whistle(level: f64, start: f64) -> Timeline {
  Timeline::starting(start, 0.0)
    .then(Approach::Linear, level, start + BIRD_VOICE.attack)
    .then(
      Approach::Exponential,
      BIRD_VOICE.fade_to,
      start + BIRD_VOICE.fade,
    )
}

#[test]
fn a_timeline_follows_the_rules_ramps_bit_for_bit() {
  let (level, start) = (0.08, 1.25);
  let gain = whistle(level, start);
  let mut checked = 0;

  // The points' times, as Web Audio's events are stamped: each ramp runs from the time of
  // the point before it to its own, `(t - T0) / (T1 - T0)` of the way.
  let (risen, faded) = (start + BIRD_VOICE.attack, start + BIRD_VOICE.fade);

  for step in 0..=1000 {
    let time = start + BIRD_VOICE.stop * f64::from(step) / 1000.0;
    let expected = if time < risen {
      linear_ramp(0.0, level, (time - start) / (risen - start))
    } else if time < faded {
      exponential_ramp(level, BIRD_VOICE.fade_to, (time - risen) / (faded - risen))
    } else {
      BIRD_VOICE.fade_to
    };

    assert_eq!(
      gain.value_at(time).to_bits(),
      expected.to_bits(),
      "at {time} s"
    );
    checked += 1;
  }

  assert_eq!(checked, 1001);
}

#[test]
fn a_timeline_holds_its_first_value_before_it_and_its_last_after_it() {
  let gain = whistle(0.1, 2.0);

  assert_eq!(gain.value_at(0.0), 0.0);
  assert_eq!(gain.value_at(100.0), BIRD_VOICE.fade_to);
  assert_eq!(gain.peak(), 0.1);
  assert_eq!(gain.start(), 2.0);
}

/// A cricket's pulse falls to 0, which an exponential ramp cannot reach: it falls in a
/// straight line, as wildlife.js has it.
#[test]
fn a_fall_to_nothing_is_a_straight_line() {
  let level = 0.04;
  let gain = Timeline::starting(0.0, 0.0)
    .then(Approach::Linear, level, CRICKET_VOICE.attack)
    .then(Approach::Linear, CRICKET_VOICE.fade_to, CRICKET_VOICE.fade);
  let middle = f64::midpoint(CRICKET_VOICE.attack, CRICKET_VOICE.fade);

  assert!((gain.value_at(middle) - level / 2.0).abs() < 1e-15);
  assert_eq!(gain.value_at(CRICKET_VOICE.fade), 0.0);
}

/// An exponential ramp from 0 stays at 0, as Web Audio's does.
#[test]
fn an_exponential_ramp_from_nothing_stays_at_nothing() {
  let gain = Timeline::starting(0.0, 0.0).then(Approach::Exponential, 1.0, 1.0);

  assert_eq!(gain.value_at(0.5), 0.0);
}

/// Easing sample by sample comes to where the rules' curve says one easing over the whole
/// time does: the property `easedToward` in automation.js promises.
#[test]
fn easing_sample_by_sample_lands_where_one_easing_over_the_whole_time_does() {
  let mut level = Eased::at(0.0, LAYER_EASE_SECONDS);
  let samples = 48_000;

  level.toward(0.2);

  for _ in 0..samples {
    level.advance(1.0 / RATE_HZ);
  }

  let expected = eased_toward(0.0, 0.2, 1.0, LAYER_EASE_SECONDS);

  assert!(
    (level.now() - expected).abs() < 1e-12,
    "{} against {expected}",
    level.now()
  );
}

/// A new target takes over from where the value stands, as a new `setTargetAtTime` does.
#[test]
fn a_new_target_eases_on_from_where_the_value_stands() {
  let mut level = Eased::at(1.0, LAYER_EASE_SECONDS);

  level.toward(0.0);
  level.advance(0.4);

  let halfway = level.now();

  level.toward(1.0);
  level.advance(0.4);

  assert_eq!(
    level.now().to_bits(),
    eased_toward(halfway, 1.0, 0.4, LAYER_EASE_SECONDS).to_bits()
  );
}
