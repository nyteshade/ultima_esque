//! `rules::models::props` against `renderer/models/props/catalog.js`. Exact.

use super::land_values::named;
use fixture_support::{Fixture, JsValue};
use rules::models::props::{PROP_KINDS, prop_kind};

/// Cases in the `propKind` group of `prop-models.json`: every model and seven unknown.
const PROP_KIND_CASES: usize = 37;

/// IDs the fixture asks about that no builder knows.
const UNKNOWN: usize = 7;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(Fixture::tracked("prop-models").group_names(), ["propKind"]);
  assert_eq!(PROP_KINDS.len() + UNKNOWN, PROP_KIND_CASES);
}

#[test]
fn prop_kind_knows_the_same_models_and_says_the_same_of_each() {
  Fixture::tracked("prop-models").check("propKind", PROP_KIND_CASES, |args| {
    prop_kind(args[0].text()).map_or(JsValue::Null, |kind| {
      named(vec![
        ("shape", kind.shape.id().into()),
        ("leafy", kind.leafy.into()),
      ])
    })
  });
}
