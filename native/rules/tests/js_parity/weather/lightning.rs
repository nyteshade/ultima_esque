//! `rules::weather::Lightning` against `renderer/weather/lightning.js`.
//!
//! The flash flickers by `Math.cos`, so it is compared within the one tolerance. When
//! lightning strikes and the thunder's delay are sums and products of draws, and the
//! flash does not feed back into them, so nothing drifts over a storm.

use fixture_support::{Fixture, JsValue};
use rules::weather::{
  FIRST_WAIT, FLASH_LIFE, FLICKER_MIDDLE, FLICKER_RATE, FLICKER_SWING, Lightning, STRIKE_WAIT,
  STRIKES_ABOVE, THUNDER_DELAY,
};
use world::rng::Mulberry32;

/// Scripted storms in the `storms` group of `weather-lightning.json`.
const STORMS: usize = 6;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("weather-lightning").group_names(),
    ["storms"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("weather-lightning").extra("constants");

  for (name, value) in [
    ("FIRST_WAIT", FIRST_WAIT),
    ("FLASH_LIFE", FLASH_LIFE),
    ("FLICKER_MIDDLE", FLICKER_MIDDLE),
    ("FLICKER_RATE", FLICKER_RATE),
    ("FLICKER_SWING", FLICKER_SWING),
    ("STRIKES_ABOVE", STRIKES_ABOVE),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }

  for (name, pair) in [
    ("STRIKE_WAIT", STRIKE_WAIT),
    ("THUNDER_DELAY", THUNDER_DELAY),
  ] {
    let listed: Vec<u64> = constants
      .field(name)
      .list()
      .iter()
      .map(|value| value.number().to_bits())
      .collect();

    assert_eq!(listed, pair.map(f64::to_bits), "{name}");
  }
}

#[test]
fn lightning_strikes_flickers_and_thunders_the_same_through_every_storm() {
  Fixture::tracked("weather-lightning").check_close("storms", STORMS, |args| {
    let mut generator = Mulberry32::new(args[0].count());
    let mut random = || generator.next_f64();
    let mut lightning = Lightning::new();

    args[1]
      .list()
      .iter()
      .enumerate()
      .filter_map(|(frame, step)| {
        let step = step.list();
        let flash = lightning.update(step[0].number(), step[1].number(), &mut random);

        // The fixture lists the frames with a strike or a flash; a flash that is not a
        // number counts, as `flash !== 0` has it.
        (flash.thunder.is_some() || flash.brightness != 0.0).then(|| {
          [
            JsValue::from(f64::from(u32::try_from(frame).unwrap())),
            flash.brightness.into(),
            flash.thunder.map_or(JsValue::Undefined, JsValue::from),
          ]
          .into_iter()
          .collect::<JsValue>()
        })
      })
      .collect()
  });
}
