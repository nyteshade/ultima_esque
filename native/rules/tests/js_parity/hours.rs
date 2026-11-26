//! `rules::interiors::hours` against `renderer/interiors/hours.js`.

use fixture_support::Fixture;
use rules::interiors::hours::{abed, within_hours};

/// Cases in the `withinHours` group of `hours.json`, as `npm run fixtures` reports them.
const WITHIN_HOURS_CASES: usize = 578;
/// Cases in the `abed` group.
const ABED_CASES: usize = 386;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("hours").group_names(),
    ["abed", "withinHours"]
  );
}

#[test]
fn within_hours_keeps_the_same_stretches_through_midnight() {
  Fixture::tracked("hours").check("withinHours", WITHIN_HOURS_CASES, |args| {
    let hours = (!args[1].is_missing()).then(|| {
      let stretch = args[1].list();

      (stretch[0].number(), stretch[1].number())
    });

    within_hours(args[0].number(), hours).into()
  });
}

#[test]
fn abed_puts_the_same_share_of_people_to_bed() {
  Fixture::tracked("hours").check("abed", ABED_CASES, |args| abed(args[0].number()).into());
}
