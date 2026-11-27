//! `rules::weather`'s cloud shadows against `renderer/weather/cloud-shadow.js`. Bit for
//! bit.

use fixture_support::{Fixture, JsValue};
use rules::weather::{
  SHADOW_DARKEST, SHADOW_LOST_TO_GRAY, SHADOW_LOWEST_LIGHT, SHADOW_SOFT_EDGE, cloud_shadow_light,
  cloud_shadow_offset, cloud_shadow_reach, cloud_shadow_strength,
};

/// Cases in the `cloudShadowStrength` group of `weather-cloud-shadow.json`.
const STRENGTH_CASES: usize = 136;
/// Cases in the `cloudShadowReach` group.
const REACH_CASES: usize = 220;
/// Cases in the `cloudShadowOffset` group.
const OFFSET_CASES: usize = 700;
/// Cases in the `cloudShadowLight` group.
const LIGHT_CASES: usize = 272;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("weather-cloud-shadow").group_names(),
    [
      "cloudShadowLight",
      "cloudShadowOffset",
      "cloudShadowReach",
      "cloudShadowStrength"
    ]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("weather-cloud-shadow").extra("constants");

  for (name, value) in [
    ("SHADOW_DARKEST", SHADOW_DARKEST),
    ("SHADOW_LOST_TO_GRAY", SHADOW_LOST_TO_GRAY),
    ("SHADOW_LOWEST_LIGHT", SHADOW_LOWEST_LIGHT),
    ("SHADOW_SOFT_EDGE", SHADOW_SOFT_EDGE),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

#[test]
fn a_cloud_shadow_is_as_dark() {
  Fixture::tracked("weather-cloud-shadow").check("cloudShadowStrength", STRENGTH_CASES, |args| {
    cloud_shadow_strength(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn a_cloud_shadow_reaches_as_far_for_each_meter_of_height() {
  Fixture::tracked("weather-cloud-shadow").check("cloudShadowReach", REACH_CASES, |args| {
    cloud_shadow_reach([args[0].number(), args[1].number(), args[2].number()])
      .into_iter()
      .map(JsValue::from)
      .collect()
  });
}

#[test]
fn a_cloud_shadow_falls_as_far_from_under_its_cloud() {
  Fixture::tracked("weather-cloud-shadow").check("cloudShadowOffset", OFFSET_CASES, |args| {
    cloud_shadow_offset(
      [args[0].number(), args[1].number(), args[2].number()],
      args[3].number(),
    )
    .into_iter()
    .map(JsValue::from)
    .collect()
  });
}

#[test]
fn the_ground_under_a_cloud_is_lit_the_same() {
  Fixture::tracked("weather-cloud-shadow").check("cloudShadowLight", LIGHT_CASES, |args| {
    cloud_shadow_light(args[0].number(), args[1].number(), args[2].number()).into()
  });
}
