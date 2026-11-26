//! `rules::models::landmarks` against `renderer/models/landmarks/catalog.js`. Exact.

use super::land_values::named;
use fixture_support::{Fixture, JsValue};
use rules::interiors::climate::Climate;
use rules::models::landmarks::{LANDMARK_KINDS, landmark_key, landmark_kind};

/// Cases in the `landmarkKind` group of `landmark-models.json`: every model and six
/// unknown.
const LANDMARK_KIND_CASES: usize = 15;
/// Cases in the `landmarkKey` group: every model in every climate and in none.
const LANDMARK_KEY_CASES: usize = 54;

/// IDs the fixture asks about that no builder knows.
const UNKNOWN: usize = 6;

/// Every climate there is.
const CLIMATES: [Climate; 5] = [
  Climate::Temperate,
  Climate::Arid,
  Climate::Boreal,
  Climate::Cold,
  Climate::Tropic,
];

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("landmark-models").group_names(),
    ["landmarkKey", "landmarkKind"]
  );
  assert_eq!(LANDMARK_KINDS.len() + UNKNOWN, LANDMARK_KIND_CASES);
  assert_eq!(
    LANDMARK_KINDS.len() * (CLIMATES.len() + 1),
    LANDMARK_KEY_CASES
  );
}

#[test]
fn landmark_kind_knows_the_same_models_and_which_have_windows() {
  Fixture::tracked("landmark-models").check("landmarkKind", LANDMARK_KIND_CASES, |args| {
    landmark_kind(args[0].text()).map_or(JsValue::Null, |kind| {
      named(vec![("glass", kind.glass.into())])
    })
  });
}

#[test]
fn landmark_key_names_a_built_model_the_same() {
  Fixture::tracked("landmark-models").check("landmarkKey", LANDMARK_KEY_CASES, |args| {
    let climate = (!args[1].is_missing()).then(|| {
      CLIMATES
        .into_iter()
        .find(|climate| climate.id() == args[1].text())
        .expect("a climate the rules know")
    });

    landmark_key(args[0].text(), climate).as_str().into()
  });
}
