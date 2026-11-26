//! `rules::weather::cloud_pixel` and `cloud_lookup` against
//! `renderer/weather/cloud-pattern.js`. Bit for bit.

use fixture_support::{Fixture, JsValue};
use rules::weather::{CLOUD_DRIFT, CLOUD_TEXELS, CLOUD_TILE, cloud_lookup, cloud_pixel};

/// Cases in the `cloudPixel` group of `weather-cloud-pattern.json`.
const CLOUD_PIXEL_CASES: usize = 1551;
/// Cases in the `cloudLookup` group.
const CLOUD_LOOKUP_CASES: usize = 407;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("weather-cloud-pattern").group_names(),
    ["cloudLookup", "cloudPixel"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("weather-cloud-pattern").extra("constants");

  assert_eq!(constants.field("CLOUD_TEXELS").count(), CLOUD_TEXELS);
  assert_eq!(
    constants.field("CLOUD_TILE").number().to_bits(),
    CLOUD_TILE.to_bits()
  );
  assert_eq!(
    constants.field("CLOUD_DRIFT").number().to_bits(),
    CLOUD_DRIFT.to_bits()
  );
}

#[test]
fn every_texel_of_the_cloud_map_is_painted_the_same() {
  Fixture::tracked("weather-cloud-pattern").check("cloudPixel", CLOUD_PIXEL_CASES, |args| {
    cloud_pixel(args[0].number(), args[1].number())
      .into_iter()
      .map(|byte| JsValue::from(f64::from(byte)))
      .collect()
  });
}

#[test]
fn the_wind_carries_the_cloud_pattern_the_same() {
  Fixture::tracked("weather-cloud-pattern").check("cloudLookup", CLOUD_LOOKUP_CASES, |args| {
    cloud_lookup(args[0].number(), args[1].number(), args[2].number())
      .into_iter()
      .map(JsValue::from)
      .collect()
  });
}
