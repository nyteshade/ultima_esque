//! `rules::weather::Bolt` against `renderer/weather/bolt-path.js`.
//!
//! The path of a bolt is sums and products of draws, compared bit for bit. Where its foot
//! stands goes through `Math.sin` and `Math.cos`, compared within the one tolerance.

use fixture_support::{Fixture, JsValue};
use rules::weather::{
  BOLT_FAR, BOLT_FOOT_BELOW_EYE, BOLT_GAIN, BOLT_NEAR, BOLT_POINTS, BOLT_SHOWS_FROM, BOLT_TOP,
  Bolt, BoltPoint, FAR_THUNDER, KINKS, bolt_glow,
};
use world::rng::Mulberry32;

/// Cases in the `layBolt` group of `weather-bolt.json`.
const LAY_BOLT_CASES: usize = 170;
/// Cases in the `boltFoot` group.
const BOLT_FOOT_CASES: usize = 223;
/// Cases in the `boltGlow` group.
const BOLT_GLOW_CASES: usize = 56;

/// A ribbon as the fixture lists it: each point as `[across, height, half]`.
fn ribbon(points: &[BoltPoint]) -> JsValue {
  points
    .iter()
    .map(|point| {
      [point.across, point.height, point.half]
        .into_iter()
        .map(JsValue::from)
        .collect::<JsValue>()
    })
    .collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("weather-bolt").group_names(),
    ["boltFoot", "boltGlow", "layBolt"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("weather-bolt").extra("constants");

  for (name, value) in [
    ("BOLT_FAR", BOLT_FAR),
    ("BOLT_FOOT_BELOW_EYE", BOLT_FOOT_BELOW_EYE),
    ("BOLT_GAIN", BOLT_GAIN),
    ("BOLT_NEAR", BOLT_NEAR),
    ("BOLT_SHOWS_FROM", BOLT_SHOWS_FROM),
    ("BOLT_TOP", BOLT_TOP),
    ("FAR_THUNDER", FAR_THUNDER),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }

  assert_eq!(constants.field("KINKS").count(), KINKS);
  assert_eq!(usize::try_from(KINKS).unwrap() + 1, BOLT_POINTS);
}

#[test]
fn a_bolt_takes_the_same_path_from_cloud_to_ground() {
  Fixture::tracked("weather-bolt").check("layBolt", LAY_BOLT_CASES, |args| {
    let mut generator = Mulberry32::new(args[1].count());
    let bolt = Bolt::lay(args[0].number(), &mut || generator.next_f64());

    JsValue::object([
      ("away", bolt.away.into()),
      ("bearing", bolt.bearing.into()),
      ("trunk", ribbon(&bolt.trunk)),
      ("fork", ribbon(&bolt.fork)),
    ])
  });
}

#[test]
fn a_bolt_stands_in_the_same_place() {
  let nowhere = BoltPoint {
    across: 0.0,
    height: 0.0,
    half: 0.0,
  };

  Fixture::tracked("weather-bolt").check_close("boltFoot", BOLT_FOOT_CASES, |args| {
    let bolt = Bolt {
      away: args[0].number(),
      bearing: args[1].number(),
      trunk: [nowhere; BOLT_POINTS],
      fork: [nowhere; BOLT_POINTS],
    };

    bolt
      .foot([args[2].number(), args[3].number(), args[4].number()])
      .into_iter()
      .map(JsValue::from)
      .collect()
  });
}

#[test]
fn a_bolt_shows_for_the_same_flashes() {
  Fixture::tracked("weather-bolt").check("boltGlow", BOLT_GLOW_CASES, |args| {
    let glow = bolt_glow(args[0].number());

    JsValue::object([
      ("opacity", glow.opacity.into()),
      ("visible", glow.visible.into()),
    ])
  });
}
