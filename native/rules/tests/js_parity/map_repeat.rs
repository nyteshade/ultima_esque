//! `rules::map_repeat` against `renderer/map-repeat.js`.

use fixture_support::Fixture;
use rules::map_repeat::{repeat_fitting, wave_number_fitting};

/// Cases in the `repeatFitting` group of `map-repeat.json`, as `npm run fixtures` reports
/// them.
const REPEAT_FITTING_CASES: usize = 353;
/// Cases in the `waveNumberFitting` group.
const WAVE_NUMBER_FITTING_CASES: usize = 299;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("map-repeat").group_names(),
    ["repeatFitting", "waveNumberFitting"]
  );
}

#[test]
fn repeat_fitting_gives_the_size_that_divides_the_map() {
  Fixture::tracked("map-repeat").check("repeatFitting", REPEAT_FITTING_CASES, |args| {
    repeat_fitting(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn wave_number_fitting_gives_whole_turns_over_the_map() {
  Fixture::tracked("map-repeat").check("waveNumberFitting", WAVE_NUMBER_FITTING_CASES, |args| {
    wave_number_fitting(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn a_fitted_pattern_is_the_same_a_whole_map_further_on() {
  // The reason the rule exists: a whole number of repeats, so nothing is left over.
  for (span, map) in [
    (140.0, 5120.0),
    (31.0, 5120.0),
    (28.0, 730.0),
    (17.0, 240.0),
  ] {
    let repeats = map / repeat_fitting(span, map);

    assert!(
      (repeats - repeats.round()).abs() < 1e-9,
      "{span} m on a map of {map} m repeats {repeats} times"
    );
  }
}
