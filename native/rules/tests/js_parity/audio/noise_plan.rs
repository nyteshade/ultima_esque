//! `rules::audio` noise against `renderer/audio/noise-plan.js`. Everything is compared
//! bit for bit: the rule is plain arithmetic.

use super::values::{WrittenDraws, assert_figures, burst, filter_shape, optional};
use fixture_support::{Fixture, JsValue};
use rules::audio::{
  BURST_END_LEVEL, BURST_Q, BURST_START_RANGE, BURST_TAIL_SECONDS, BURST_TUNE, BURST_TUNE_RANGE,
  BurstShape, LAYER_EASE_SECONDS, LAYER_Q, LAYER_RATE, LAYER_RATE_RANGE, NOISE_SECONDS,
  SAMPLE_SPAN, burst_plan, fill_noise, layer_plan, noise_length,
};
use world::rng::Mulberry32;

/// Cases in the `noiseLength` group of `audio-noise-plan.json`, as the generator reports
/// them.
const NOISE_LENGTH_CASES: usize = 57;
/// Buffers in the `fillNoise` group.
const FILL_NOISE_CASES: usize = 8;
/// Cases in the `layerPlan` group.
const LAYER_PLAN_CASES: usize = 484;
/// Cases in the `burstPlan` group.
const BURST_PLAN_CASES: usize = 414;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("audio-noise-plan").group_names(),
    ["burstPlan", "fillNoise", "layerPlan", "noiseLength"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  assert_figures(
    &Fixture::tracked("audio-noise-plan").extra("constants"),
    &[
      ("NOISE_SECONDS", NOISE_SECONDS),
      ("SAMPLE_SPAN", SAMPLE_SPAN),
      ("LAYER_Q", LAYER_Q),
      ("LAYER_RATE", LAYER_RATE),
      ("LAYER_RATE_RANGE", LAYER_RATE_RANGE),
      ("LAYER_EASE_SECONDS", LAYER_EASE_SECONDS),
      ("BURST_Q", BURST_Q),
      ("BURST_TUNE", BURST_TUNE),
      ("BURST_TUNE_RANGE", BURST_TUNE_RANGE),
      ("BURST_END_LEVEL", BURST_END_LEVEL),
      ("BURST_START_RANGE", BURST_START_RANGE),
      ("BURST_TAIL_SECONDS", BURST_TAIL_SECONDS),
    ],
  );
}

#[test]
fn the_loop_of_noise_is_as_long() {
  Fixture::tracked("audio-noise-plan").check("noiseLength", NOISE_LENGTH_CASES, |args| {
    noise_length(args[0].number()).into()
  });
}

#[test]
fn the_loop_of_noise_is_the_same_samples_from_the_same_seed() {
  Fixture::tracked("audio-noise-plan").check("fillNoise", FILL_NOISE_CASES, |args| {
    let mut generator = Mulberry32::new(args[0].count());
    let mut random = || generator.next_f64();
    let mut samples = vec![0.0_f32; usize::try_from(args[1].count()).unwrap()];

    fill_noise(&mut samples, &mut random);

    JsValue::object([
      (
        "samples",
        samples
          .iter()
          .map(|&sample| JsValue::from(f64::from(sample)))
          .collect(),
      ),
      ("next", random().into()),
    ])
  });
}

#[test]
fn a_layer_is_set_up_the_same() {
  Fixture::tracked("audio-noise-plan").check("layerPlan", LAYER_PLAN_CASES, |args| {
    let mut draws = WrittenDraws::read(&args[3]);
    let plan = layer_plan(
      filter_shape(&args[0]),
      args[1].number(),
      optional(&args[2]),
      &mut || draws.next(),
    );

    JsValue::object([
      (
        "plan",
        JsValue::object([
          ("type", plan.filter.name().into()),
          ("frequency", plan.frequency.into()),
          ("q", plan.q.into()),
          ("rate", plan.rate.into()),
        ]),
      ),
      ("taken", draws.taken()),
    ])
  });
}

#[test]
fn a_burst_is_shaped_the_same() {
  Fixture::tracked("audio-noise-plan").check("burstPlan", BURST_PLAN_CASES, |args| {
    let mut draws = WrittenDraws::read(&args[5]);
    let shape = BurstShape {
      filter: filter_shape(&args[0]),
      frequency: args[1].number(),
      q: optional(&args[2]),
      level: args[3].number(),
      seconds: args[4].number(),
    };
    let plan = burst_plan(&shape, &mut || draws.next());

    JsValue::object([("plan", burst(&plan)), ("taken", draws.taken())])
  });
}
