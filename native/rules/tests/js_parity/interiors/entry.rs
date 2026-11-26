//! `rules::interiors::entry_for` and `PlaceKey` against
//! `renderer/interiors/place-key.js`. Bit for bit; a key is compared as the text the
//! JavaScript writes.

use super::support::{object, read_climate};
use fixture_support::{Fixture, JsValue};
use rules::RulesError;
use rules::interiors::climate::Climate;
use rules::interiors::{PlaceKey, PlaceKind, entry_for};

/// Cases in the `entryFor` group of `interior-entry.json`.
const ENTRY_CASES: usize = 484;
/// Cases in the `readPlaceKey` group.
const READ_CASES: usize = 58;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("interior-entry").group_names(),
    ["entryFor", "readPlaceKey"]
  );
}

#[test]
fn the_planned_places_are_the_javascript_ones_in_order() {
  let planned = Fixture::tracked("interior-entry").extra("planned");
  let names: Vec<&str> = planned.list().iter().map(JsValue::text).collect();

  assert_eq!(names, PlaceKind::ALL.map(PlaceKind::id));
}

#[test]
fn a_landmark_opens_into_the_same_place() {
  Fixture::tracked("interior-entry").check("entryFor", ENTRY_CASES, |args| {
    // With no climate given the JavaScript builds for temperate country.
    let climate = read_climate(&args[3]).unwrap_or(Climate::Temperate);

    entry_for(args[0].text(), args[1].number(), args[2].number(), climate)
      .map_or(JsValue::Null, |key| key.text().as_str().into())
  });
}

#[test]
fn a_key_reads_back_as_the_same_place_or_is_refused_in_the_same_words() {
  Fixture::tracked("interior-entry").check("readPlaceKey", READ_CASES, |args| {
    let key = args[0].text();

    match PlaceKey::parse(key) {
      Ok(place) => {
        assert_eq!(place.text(), key, "a key is written back as it was read");

        match place {
          PlaceKey::Dungeon { style, seed, level } => JsValue::object([
            ("dungeon", style.id().into()),
            ("seed", seed.into()),
            ("level", level.into()),
          ]),
          PlaceKey::Planned { kind, climate, .. } => object(vec![
            ("plan", Some(kind.id().into())),
            ("seed", place.plan_seed().map(JsValue::from)),
            (
              "climate",
              Some(climate.map_or(JsValue::Undefined, |climate| climate.id().into())),
            ),
          ]),
        }
      }
      Err(refusal @ (RulesError::NoPlan(_) | RulesError::MalformedKey(_))) => JsValue::object([
        ("throws", "Error".into()),
        ("message", refusal.to_string().as_str().into()),
      ]),
      Err(other) => panic!("{key:?} was refused as {other}"),
    }
  });
}
