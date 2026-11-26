//! `rules::weather`'s cloud look against `renderer/weather/cloud-look.js`.
//!
//! `cloudEdgeFor` and `cloudTint` go through `Math.pow` (the cover's curve, and the sRGB
//! curve of the storm colour), so they are compared within the one tolerance; the rest
//! are bit for bit.

use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::weather::{
  CLOUD_CLEAR_FROM, CLOUD_EDGE_CURVE, CLOUD_EDGE_FALL, CLOUD_HEIGHT, CLOUD_RADIUS, CLOUD_SOFT_EDGE,
  CLOUD_STORM, CLOUD_UNDERSIDE_DARK, CLOUD_UNDERSIDE_FROM, CLOUD_UNDERSIDE_FULL, CLOUD_WHITE,
  cloud_edge_for, cloud_layer_height, cloud_opacity, cloud_rim_alpha, cloud_tint, cloud_underside,
};

/// Cases in the `cloudLayerHeight` group of `weather-cloud-look.json`.
const LAYER_HEIGHT_CASES: usize = 6;
/// Cases in the `cloudEdgeFor` group.
const EDGE_CASES: usize = 111;
/// Cases in the `cloudTint` group.
const TINT_CASES: usize = 145;
/// Cases in the `cloudRimAlpha` group.
const RIM_CASES: usize = 11;
/// Cases in the `cloudOpacity` group.
const OPACITY_CASES: usize = 308;
/// Cases in the `cloudUnderside` group.
const UNDERSIDE_CASES: usize = 252;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("weather-cloud-look").group_names(),
    [
      "cloudEdgeFor",
      "cloudLayerHeight",
      "cloudOpacity",
      "cloudRimAlpha",
      "cloudTint",
      "cloudUnderside"
    ]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("weather-cloud-look").extra("constants");

  for (name, value) in [
    ("CLOUD_CLEAR_FROM", CLOUD_CLEAR_FROM),
    ("CLOUD_EDGE_CURVE", CLOUD_EDGE_CURVE),
    ("CLOUD_EDGE_FALL", CLOUD_EDGE_FALL),
    ("CLOUD_HEIGHT", CLOUD_HEIGHT),
    ("CLOUD_RADIUS", CLOUD_RADIUS),
    ("CLOUD_SOFT_EDGE", CLOUD_SOFT_EDGE),
    ("CLOUD_UNDERSIDE_DARK", CLOUD_UNDERSIDE_DARK),
    ("CLOUD_UNDERSIDE_FROM", CLOUD_UNDERSIDE_FROM),
    ("CLOUD_UNDERSIDE_FULL", CLOUD_UNDERSIDE_FULL),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }

  assert_eq!(constants.field("CLOUD_WHITE").text(), hex_text(CLOUD_WHITE));
  assert_eq!(constants.field("CLOUD_STORM").text(), hex_text(CLOUD_STORM));
}

#[test]
fn the_cloud_layer_hangs_as_high_above_the_sea() {
  Fixture::tracked("weather-cloud-look").check("cloudLayerHeight", LAYER_HEIGHT_CASES, |args| {
    cloud_layer_height(args[0].number()).into()
  });
}

#[test]
fn clouds_grow_with_the_cover_the_same() {
  Fixture::tracked("weather-cloud-look").check_close("cloudEdgeFor", EDGE_CASES, |args| {
    cloud_edge_for(args[0].number()).into()
  });
}

#[test]
fn clouds_are_tinted_toward_rain_cloud_and_by_the_daylight_the_same() {
  Fixture::tracked("weather-cloud-look").check_close("cloudTint", TINT_CASES, |args| {
    cloud_tint(args[0].number(), args[1].number())
      .into_iter()
      .map(JsValue::from)
      .collect()
  });
}

#[test]
fn the_cloud_disc_is_clear_from_the_same_distance_out() {
  Fixture::tracked("weather-cloud-look").check("cloudRimAlpha", RIM_CASES, |args| {
    cloud_rim_alpha(args[0].number()).into()
  });
}

#[test]
fn cloud_hides_the_sky_the_same() {
  Fixture::tracked("weather-cloud-look").check("cloudOpacity", OPACITY_CASES, |args| {
    cloud_opacity(args[0].number(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn the_underside_of_a_cloud_grays_the_same() {
  Fixture::tracked("weather-cloud-look").check("cloudUnderside", UNDERSIDE_CASES, |args| {
    cloud_underside(args[0].number(), args[1].number()).into()
  });
}
