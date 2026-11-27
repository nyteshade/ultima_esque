//! `rules::dry_ground` against `renderer/dry-ground.js`. Exact: the rule is one
//! subtraction, one multiplication and one comparison, and both languages round each of
//! them the same way.

use fixture_support::Fixture;
use rules::dry_ground::{highest_sea, is_dry_ground};

/// Cases in the `isDryGround` group of `dry-ground.json`, as `npm run fixtures` reports
/// them.
const DRY_CASES: usize = 825;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("dry-ground").group_names(),
    ["isDryGround"]
  );
}

#[test]
fn the_sea_reaches_as_high_as_the_javascript_one() {
  let constants = Fixture::tracked("dry-ground").extra("constants");

  assert_eq!(
    highest_sea().to_bits(),
    constants.field("HIGHEST_SEA").number().to_bits()
  );
}

#[test]
fn the_same_ground_is_dry() {
  Fixture::tracked("dry-ground").check("isDryGround", DRY_CASES, |args| {
    is_dry_ground(args[0].number(), args[1].number(), args[2].number()).into()
  });
}
