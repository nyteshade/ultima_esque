//! `rules::audio` layers and levels against `renderer/audio/soundscape-levels.js`.
//!
//! The swell of the surf and the swing of the gusts are sines of the clock and are
//! compared within the one tolerance of `Fixture::check_close`. The levels take those as
//! figures already worked out, so they, the gusts' tuning and the meter are plain
//! arithmetic and are held bit for bit.

use super::values::{assert_figures, scene};
use fixture_support::{Fixture, JsValue};
use rules::audio::{
  DEEP_LEVEL, FIRE_LEVEL, GUST_LEVEL, GUST_RATE, GUST_TUNE, GUST_TUNE_RISE, Layer, MASTER_LEVEL,
  METER_SAMPLES, MUTE_EASE_SECONDS, PATTER_LEVEL, PATTER_ON_ROOF, RAIN_LEVEL, SHELTERED_SHARE,
  SURF_LEVEL, SWELL_DEPTH, SWELL_DRIFT_RATE, SWELL_MEAN, SWELL_RATE, WIND_CALM, WIND_LEVEL,
  gust_swing, gust_tune, layer_levels, meter_level, sea_swell, weather_share,
};

/// Cases in the `seaSwell` and in the `gustSwing` group of `audio-soundscape-levels.json`,
/// as the generator reports them.
const SWING_CASES: usize = 311;
/// Cases in the `layerLevels` group.
const LAYER_LEVELS_CASES: usize = 866;
/// Cases in the `weatherShare` group: in the open, under a roof, under the sea and both.
const WEATHER_SHARE_CASES: usize = 4;
/// Cases in the `gustTune` group.
const GUST_TUNE_CASES: usize = 114;
/// Stretches of sound in the `meterLevel` group.
const METER_LEVEL_CASES: usize = 12;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("audio-soundscape-levels").group_names(),
    [
      "gustSwing",
      "gustTune",
      "layerLevels",
      "meterLevel",
      "seaSwell",
      "weatherShare"
    ]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("audio-soundscape-levels").extra("constants");

  assert_eq!(
    usize::try_from(constants.field("METER_SAMPLES").count()).unwrap(),
    METER_SAMPLES
  );
  assert_figures(
    &constants,
    &[
      ("MASTER_LEVEL", MASTER_LEVEL),
      ("MUTE_EASE_SECONDS", MUTE_EASE_SECONDS),
      ("SHELTERED_SHARE", SHELTERED_SHARE),
      ("WIND_LEVEL", WIND_LEVEL),
      ("WIND_CALM", WIND_CALM),
      ("GUST_LEVEL", GUST_LEVEL),
      ("GUST_TUNE", GUST_TUNE),
      ("GUST_TUNE_RISE", GUST_TUNE_RISE),
      ("GUST_RATE", GUST_RATE),
      ("RAIN_LEVEL", RAIN_LEVEL),
      ("PATTER_LEVEL", PATTER_LEVEL),
      ("PATTER_ON_ROOF", PATTER_ON_ROOF),
      ("SURF_LEVEL", SURF_LEVEL),
      ("SWELL_MEAN", SWELL_MEAN),
      ("SWELL_DEPTH", SWELL_DEPTH),
      ("SWELL_RATE", SWELL_RATE),
      ("SWELL_DRIFT_RATE", SWELL_DRIFT_RATE),
      ("DEEP_LEVEL", DEEP_LEVEL),
      ("FIRE_LEVEL", FIRE_LEVEL),
    ],
  );
}

#[test]
fn the_layers_are_the_same_filters_started_in_the_same_order() {
  let fixture = Fixture::tracked("audio-soundscape-levels");
  let layers = fixture.extra("constants");
  let names = fixture.extra("layerNames");

  assert_eq!(names.list().len(), Layer::ALL.len());

  for (name, layer) in names.list().iter().zip(Layer::ALL) {
    let filter = layer.filter();
    let port = JsValue::object([
      ("type", filter.filter.name().into()),
      ("frequency", filter.frequency.into()),
      ("q", filter.q.into()),
    ]);

    assert_eq!(name.text(), layer.name());
    assert!(
      layers.field("LAYERS").field(layer.name()).same_as(&port),
      "{name:?}"
    );
  }
}

#[test]
fn the_surf_swells_the_same() {
  Fixture::tracked("audio-soundscape-levels").check_close("seaSwell", SWING_CASES, |args| {
    sea_swell(args[0].number()).into()
  });
}

#[test]
fn the_gusts_come_and_go_the_same() {
  Fixture::tracked("audio-soundscape-levels").check_close("gustSwing", SWING_CASES, |args| {
    gust_swing(args[0].number()).into()
  });
}

#[test]
fn every_layer_is_as_loud_for_a_scene() {
  Fixture::tracked("audio-soundscape-levels").check("layerLevels", LAYER_LEVELS_CASES, |args| {
    let levels = layer_levels(&scene(&args[0]), args[1].number(), args[2].number());

    JsValue::object([
      ("wind", levels.wind.into()),
      ("gust", levels.gust.into()),
      ("rain", levels.rain.into()),
      ("patter", levels.patter.into()),
      ("surf", levels.surf.into()),
      ("deep", levels.deep.into()),
      ("fire", levels.fire.into()),
    ])
  });
}

#[test]
fn as_much_of_the_weathers_sound_reaches_the_listener() {
  Fixture::tracked("audio-soundscape-levels").check("weatherShare", WEATHER_SHARE_CASES, |args| {
    weather_share(&scene(&args[0])).into()
  });
}

#[test]
fn the_gusts_are_tuned_the_same() {
  Fixture::tracked("audio-soundscape-levels").check("gustTune", GUST_TUNE_CASES, |args| {
    gust_tune(args[0].number()).into()
  });
}

#[test]
fn the_mix_measures_as_loud() {
  Fixture::tracked("audio-soundscape-levels").check("meterLevel", METER_LEVEL_CASES, |args| {
    let wave: Vec<f32> = args[0].list().iter().map(JsValue::float32).collect();

    meter_level(&wave).into()
  });
}
