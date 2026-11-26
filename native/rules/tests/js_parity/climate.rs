//! `rules::interiors::climate` and the regional styles against
//! `renderer/interiors/climate.js`.

use super::support::{MadeUpWorld, refusal};
use fixture_support::{Fixture, JsValue};
use rules::interiors::climate::{Climate, climate_around, climate_of};
use rules::interiors::{RegionalStyle, regional_style};

/// Cases in the `climateOf` group of `climate.json`, as `npm run fixtures` reports them.
const CLIMATE_OF_CASES: usize = 374;
/// Cases in the `climateAround` group.
const CLIMATE_AROUND_CASES: usize = 686;
/// Cases in the `regional` group: one for each climate.
const REGIONAL_CASES: usize = 5;

/// Every climate there is.
const CLIMATES: [Climate; REGIONAL_CASES] = [
  Climate::Temperate,
  Climate::Arid,
  Climate::Boreal,
  Climate::Cold,
  Climate::Tropic,
];

/// A style as climate.js holds it.
fn style(style: &RegionalStyle) -> JsValue {
  let colors = |list: [&str; 3]| list.into_iter().map(JsValue::from).collect();

  JsValue::object([
    ("walls", colors(style.walls)),
    ("roofs", colors(style.roofs)),
    ("timber", style.timber.into()),
    ("flat", style.flat.into()),
    ("ground", style.ground.into()),
    ("bare", style.bare.into()),
    ("trees", style.trees.into()),
  ])
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("climate").group_names(),
    ["climateAround", "climateOf", "regional"]
  );
}

#[test]
fn climate_of_counts_the_same_votes_and_breaks_ties_the_same_way() {
  Fixture::tracked("climate").check("climateOf", CLIMATE_OF_CASES, |args| {
    let around: Vec<&str> = args[0].list().iter().map(JsValue::text).collect();

    climate_of(&around).id().into()
  });
}

#[test]
fn climate_around_reads_the_same_country_round_a_point() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  Fixture::tracked("climate").check("climateAround", CLIMATE_AROUND_CASES, |args| {
    climate_around(
      &world.manifest,
      &sampler,
      args[0].number(),
      args[1].number(),
    )
    .map_or_else(refusal, |climate| climate.id().into())
  });
}

#[test]
fn regional_style_builds_each_climate_as_the_javascript_does() {
  Fixture::tracked("climate").check("regional", REGIONAL_CASES, |args| {
    let climate = CLIMATES
      .into_iter()
      .find(|climate| climate.id() == args[0].text())
      .expect("a climate the port knows");

    regional_style(climate).map_or(JsValue::Undefined, style)
  });
}
