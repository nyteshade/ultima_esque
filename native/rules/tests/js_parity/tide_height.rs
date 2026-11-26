//! `rules::tide_height` against `renderer/tide-height.js`.

use fixture_support::Fixture;
use rules::tide_height::{TIDE_REACH, tide_at};

/// Cases in the `tideAt` group of `tide-height.json`, as `npm run fixtures` reports them.
const TIDE_AT_CASES: usize = 288;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(Fixture::tracked("tide-height").group_names(), ["tideAt"]);
}

#[test]
fn the_tide_reaches_as_far_as_the_javascript_one() {
  let constants = Fixture::tracked("tide-height").extra("constants");

  assert_eq!(
    TIDE_REACH.to_bits(),
    constants.field("TIDE_REACH").number().to_bits()
  );
}

#[test]
fn tide_at_is_high_at_half_past_one_and_follows_the_same_curve() {
  // Compared within the one tolerance: cosine differs from V8's in the last place for
  // eleven answers of this fixture.
  Fixture::tracked("tide-height").check_close("tideAt", TIDE_AT_CASES, |args| {
    tide_at(args[0].number()).into()
  });
}
