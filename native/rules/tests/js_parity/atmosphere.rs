//! `rules::atmosphere` against `advance` in `renderer/atmosphere.js`.

use fixture_support::{Fixture, JsValue};
use rules::atmosphere::{Air, CLEAR_NOON_LIGHT, Conditions, flash_sky};
use rules::daylight::Daylight;

/// Cases in the `air` group of `atmosphere.json`, as `npm run fixtures` reports them.
const AIR_CASES: usize = 480;

/// The weather as the fixture writes it: one number per measure, by its JavaScript name.
fn conditions(value: &JsValue) -> Conditions {
  let measure = |name: &str| value.field(name).number();

  Conditions {
    cover: measure("cover"),
    gray: measure("gray"),
    sun: measure("sun"),
    ambient: measure("ambient"),
    visibility: measure("visibility"),
    fall: measure("fall"),
    wind: measure("wind"),
    storm: measure("storm"),
  }
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(Fixture::tracked("atmosphere").group_names(), ["air"]);
}

#[test]
fn clear_weather_is_the_clear_of_the_browser_version() {
  let clear = Fixture::tracked("atmosphere").extra("constants");

  assert_eq!(conditions(clear.field("clear")), Conditions::CLEAR);
}

#[test]
fn the_air_lights_the_world_and_colours_the_haze_as_advance_does() {
  // Compared within the one tolerance: the light comes from `Daylight::at`, which goes
  // through sine and cosine.
  Fixture::tracked("atmosphere").check_close("air", AIR_CASES, |args| {
    let light = Daylight::at(args[0].number(), args[1].number());
    let air = Air::under(
      &light,
      &conditions(&args[2]),
      args[3].number(),
      args[4].number(),
    );

    JsValue::object([
      ("dim", air.dim.into()),
      ("sunLevel", air.sun_level.into()),
      ("skyLevel", air.sky_level.into()),
      ("haze", air.haze.into_iter().map(JsValue::from).collect()),
      ("dust", air.dust.into()),
    ])
  });
}

#[test]
fn on_a_clear_day_the_haze_is_the_horizon_and_the_light_is_the_days_own() {
  let light = Daylight::at(12.0, 3.0);
  let air = Air::under(&light, &Conditions::CLEAR, 0.0, 0.0);

  assert_eq!(air.haze, light.horizon);
  assert_eq!(air.sun_level.to_bits(), light.light_level.to_bits());
  assert_eq!(air.sky_level.to_bits(), light.ambient.to_bits());
  assert_eq!(air.dust.to_bits(), 0.0_f64.to_bits());
  assert_eq!(air.dim.to_bits(), 1.0_f64.to_bits());
}

#[test]
fn a_flash_is_bright_against_the_light_already_there_and_never_passes_a_clear_noon() {
  // Night, a storm's dark day, an overcast day and a clear noon, as (sun, sky) shares of
  // a clear noon.
  let lights = [(0.02, 0.2), (0.1, 0.45), (0.3, 0.7), (1.0, 1.0)];
  // The light on a surface facing up, counted as `flash_sky` counts it.
  let total = |sun: f64, sky: f64| sun * (CLEAR_NOON_LIGHT - 1.0) + sky;
  let lift = |sun: f64, sky: f64| total(sun, sky + flash_sky(1.0, sun, sky)) / total(sun, sky);

  for (sun, sky) in lights {
    let lit = total(sun, sky + flash_sky(1.0, sun, sky));

    assert!(
      lit <= CLEAR_NOON_LIGHT + 1e-12,
      "({sun}, {sky}) lit to {lit}"
    );
    assert_eq!(flash_sky(0.0, sun, sky).to_bits(), 0.0_f64.to_bits());
  }

  // At night a flash lifts the land more than fivefold (7.7 times by the figures here);
  // under a storm's dark day it more than doubles the light; at a clear noon it adds
  // nothing.
  assert!(lift(0.02, 0.2) > 5.0);
  assert!(lift(0.1, 0.45) > 2.0);
  assert_eq!(flash_sky(1.0, 1.0, 1.0).to_bits(), 0.0_f64.to_bits());
}
