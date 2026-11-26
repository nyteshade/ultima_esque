//! `rules::interiors::wall_spot` against `renderer/interiors/wall-spot.js`. Compared
//! within the one tolerance: a place on a turned wall is a sine and a cosine.

use super::support::point;
use fixture_support::Fixture;
use rules::interiors::wall_spot::{
  FACING_EAST, FACING_NORTH, FACING_SOUTH, FACING_WEST, wall_spot,
};

/// Cases in the `wallSpot` group of `interior-window.json`.
const WALL_SPOT_CASES: usize = 440;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("interior-window").group_names(),
    ["wallSpot"]
  );
}

#[test]
fn the_four_facings_are_the_javascript_ones() {
  let constants = Fixture::tracked("interior-window").extra("constants");

  for (name, value) in [
    ("south", FACING_SOUTH),
    ("east", FACING_EAST),
    ("north", FACING_NORTH),
    ("west", FACING_WEST),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

#[test]
fn a_place_on_a_wall_is_found_the_same_however_it_is_turned() {
  Fixture::tracked("interior-window").check_close("wallSpot", WALL_SPOT_CASES, |args| {
    let n = |index: usize| args[index].number();

    point(wall_spot(n(0), n(1), n(2), n(3), n(4), n(5), n(6)))
  });
}
