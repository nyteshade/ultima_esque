//! `rules::interiors::place_side` against `renderer/interiors/place-side.js`. Exact: the
//! rule compares a number with a figure and writes the refusal in the same words, and a
//! number in those words is written as JavaScript writes it.

use super::support::refusal;
use fixture_support::{Fixture, JsValue};
use rules::interiors::place_side::{LONGEST_SIDE, place_side};

/// Cases in the `placeSide` group of `place-side.json`, as `npm run fixtures` reports
/// them.
const SIDE_CASES: usize = 443;

/// A name from the fixture, kept for the rest of the test run: the port takes what a side
/// is called as `&'static str`.
fn kept(value: &JsValue) -> &'static str {
  Box::leak(value.text().to_owned().into_boxed_str())
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(Fixture::tracked("place-side").group_names(), ["placeSide"]);
}

#[test]
fn the_longest_side_is_the_javascript_one() {
  let constants = Fixture::tracked("place-side").extra("constants");

  assert_eq!(
    LONGEST_SIDE.to_bits(),
    constants.field("LONGEST_SIDE").number().to_bits()
  );
}

#[test]
fn a_side_is_kept_or_refused_in_the_same_words() {
  Fixture::tracked("place-side").check("placeSide", SIDE_CASES, |args| {
    match place_side(args[0].number(), kept(&args[1])) {
      Ok(side) => side.into(),
      Err(error) => refusal(error),
    }
  });
}
