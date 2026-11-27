//! `rules::weather::outlook` against `renderer/weather/outlook.js`. Exact: the rule is
//! one comparison of two numbers, and both languages compare them the same way.

use fixture_support::Fixture;
use rules::weather::outlook::{DRIVEN_IN, fair_enough_to_be_out};

/// Cases in the `fairEnoughToBeOut` group of `weather-outlook.json`, as
/// `npm run fixtures` reports them.
const FAIR_CASES: usize = 190;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("weather-outlook").group_names(),
    ["fairEnoughToBeOut"]
  );
}

#[test]
fn people_go_in_at_the_same_fall_as_in_the_browser() {
  let constants = Fixture::tracked("weather-outlook").extra("constants");

  assert_eq!(
    DRIVEN_IN.to_bits(),
    constants.field("DRIVEN_IN").number().to_bits()
  );
}

#[test]
fn the_same_fall_keeps_people_out_or_sends_them_in() {
  Fixture::tracked("weather-outlook").check("fairEnoughToBeOut", FAIR_CASES, |args| {
    fair_enough_to_be_out(args[0].number()).into()
  });
}
