//! `rules::interiors::flicker` against `flickerLevel` in `renderer/interiors/flicker.js`.
//! Compared within the one tolerance: the waver is a sum of sines.

use fixture_support::Fixture;
use rules::interiors::flicker::flicker_level;

/// Cases in the `flickerLevel` group of `interior-flicker.json`.
const FLICKER_CASES: usize = 279;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("interior-flicker").group_names(),
    ["flickerLevel"]
  );
}

#[test]
fn a_flame_wavers_the_same() {
  Fixture::tracked("interior-flicker").check_close("flickerLevel", FLICKER_CASES, |args| {
    flicker_level(args[0].number(), args[1].number()).into()
  });
}
