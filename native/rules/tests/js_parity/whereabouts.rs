//! `rules::whereabouts` against `renderer/whereabouts.js`, over the made-up world.

use super::support::{MadeUpWorld, refusal};
use fixture_support::{Fixture, JsValue};
use rules::whereabouts::whereabouts;

/// Cases in the `whereabouts` group of `whereabouts.json`, as `npm run fixtures` reports
/// them.
const WHEREABOUTS_CASES: usize = 2385;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("whereabouts").group_names(),
    ["whereabouts"]
  );
}

#[test]
fn whereabouts_names_the_same_ground_ice_latitude_and_cold() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  Fixture::tracked("whereabouts").check("whereabouts", WHEREABOUTS_CASES, |args| {
    let manifest = world.manifest_with(&args[0], &args[1]);
    let found = whereabouts(
      &manifest,
      &sampler,
      args[2].number(),
      args[3].number(),
      args[4].number(),
    );

    found.map_or_else(refusal, |place| {
      JsValue::object([
        ("terrain", place.terrain.into()),
        ("onIce", place.on_ice.into()),
        ("latitude", place.latitude.into()),
        ("freezing", place.freezing.into()),
      ])
    })
  });
}
