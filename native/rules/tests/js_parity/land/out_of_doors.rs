//! `rules::out_of_doors` against `renderer/out-of-doors.js`. Exact.

use fixture_support::Fixture;
use rules::out_of_doors::Outdoors;

/// Cases in the `outOfDoors` group of `out-of-doors.json`.
const OUT_OF_DOORS_CASES: usize = 360;

/// Everyone the rule knows, in the order the fixture's `untils` lists their figures.
const EVERYONE: [Outdoors; 3] = [Outdoors::Farmhands, Outdoors::Gulls, Outdoors::Posts];

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("out-of-doors").group_names(),
    ["outOfDoors"]
  );
}

#[test]
fn each_goes_in_at_the_glow_javascript_names() {
  let untils = Fixture::tracked("out-of-doors").extra("untils");

  assert_eq!(untils.list().len(), EVERYONE.len());

  for (who, until) in EVERYONE.iter().zip(untils.list()) {
    assert_eq!(who.until().to_bits(), until.number().to_bits());
  }
}

#[test]
fn out_of_doors_sends_the_same_people_in_at_the_same_glow_and_the_same_rain() {
  Fixture::tracked("out-of-doors").check("outOfDoors", OUT_OF_DOORS_CASES, |args| {
    let until = args[2].number();
    let who = EVERYONE
      .into_iter()
      .find(|who| who.until().to_bits() == until.to_bits())
      .expect("a glow someone goes in at");

    who.out(args[0].number(), args[1].number()).into()
  });
}
