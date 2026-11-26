//! `rules::day_clock` against the clock inside `renderer/daylight.js`.

use fixture_support::{Fixture, JsValue};
use rules::day_clock::{DAY_SECONDS, DayClock};
use rules::daylight::{START_DAYS, START_HOUR};
use rules::frame_step::LONGEST_STEP;

/// Cases in the `advance` group of `day-clock.json`, as `npm run fixtures` reports them.
const ADVANCE_CASES: usize = 210;
/// Cases in the `skip` group.
const SKIP_CASES: usize = 156;

/// A clock as the list JavaScript writes its hour and days in.
fn pair(clock: DayClock) -> JsValue {
  [clock.hour, clock.days]
    .into_iter()
    .map(JsValue::from)
    .collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("day-clock").group_names(),
    ["advance", "skip"]
  );
}

#[test]
fn a_day_lasts_twenty_four_minutes_and_starts_where_the_browser_version_starts() {
  let mut clock = DayClock::START;

  assert_eq!(DAY_SECONDS.to_bits(), (24.0_f64 * 60.0).to_bits());
  assert_eq!(clock.hour.to_bits(), START_HOUR.to_bits());
  assert_eq!(clock.days.to_bits(), START_DAYS.to_bits());
  assert_eq!(DayClock::at_hour(17.5).days.to_bits(), START_DAYS.to_bits());

  // One real minute is one game hour, so the longest step is a six-hundredth of one,
  // and no single frame moves the clock further.
  clock.advance(LONGEST_STEP);
  assert_eq!(
    clock.hour.to_bits(),
    (START_HOUR + LONGEST_STEP / 60.0).to_bits()
  );
  clock.advance(60.0);
  assert_eq!(
    clock.hour.to_bits(),
    (START_HOUR + LONGEST_STEP / 60.0 + LONGEST_STEP / 60.0).to_bits()
  );
}

#[test]
fn a_frame_that_is_not_a_finite_length_leaves_the_clock_where_it_is() {
  for length in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.5] {
    let mut clock = DayClock::START;

    clock.advance(length);
    assert_eq!(clock, DayClock::START, "a frame of {length} s");
    clock.advance(1.0 / 60.0);
    assert!(clock.hour > START_HOUR);
  }
}

#[test]
fn advance_moves_the_clock_as_update_does_bit_for_bit() {
  Fixture::tracked("day-clock").check("advance", ADVANCE_CASES, |args| {
    let mut clock = DayClock {
      hour: args[0].number(),
      days: args[1].number(),
    };

    clock.advance(args[2].number());

    pair(clock)
  });
}

#[test]
fn skip_jumps_the_clock_as_skip_does_bit_for_bit() {
  Fixture::tracked("day-clock").check("skip", SKIP_CASES, |args| {
    let mut clock = DayClock {
      hour: args[0].number(),
      days: args[1].number(),
    };

    clock.skip(args[2].number());

    pair(clock)
  });
}
