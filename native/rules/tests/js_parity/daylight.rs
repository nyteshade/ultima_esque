//! `rules::daylight` against `renderer/daylight.js`.

use fixture_support::{Fixture, JsValue};
use rules::daylight::{Daylight, LUNAR_DAYS, START_HOUR};

/// Cases in the `daylight` group of `daylight.json`, as `npm run fixtures` reports them.
const DAYLIGHT_CASES: usize = 310;

/// Three numbers as the list JavaScript writes them in.
fn triple(values: [f64; 3]) -> JsValue {
  values.into_iter().map(JsValue::from).collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(Fixture::tracked("daylight").group_names(), ["daylight"]);
}

#[test]
fn the_clock_starts_and_the_moon_turns_as_in_javascript() {
  let constants = Fixture::tracked("daylight").extra("constants");

  assert_eq!(
    START_HOUR.to_bits(),
    constants.field("START_HOUR").number().to_bits()
  );
  assert_eq!(
    LUNAR_DAYS.to_bits(),
    constants.field("LUNAR_DAYS").number().to_bits()
  );
}

#[test]
fn daylight_puts_the_sun_and_moon_in_the_same_sky_with_the_same_light() {
  // Compared within the one tolerance: every part goes through sine or cosine.
  Fixture::tracked("daylight").check_close("daylight", DAYLIGHT_CASES, |args| {
    let light = Daylight::at(args[0].number(), args[1].number());

    JsValue::object([
      ("moonPhase", light.moon_phase.into()),
      ("day", light.day.into()),
      ("dusk", light.dusk.into()),
      ("sun", triple(light.sun)),
      ("moon", triple(light.moon)),
      ("lightDirection", triple(light.light_direction)),
      ("lightColor", triple(light.light_color)),
      ("lightLevel", light.light_level.into()),
      ("ambient", light.ambient.into()),
      ("horizon", triple(light.horizon)),
    ])
  });
}
