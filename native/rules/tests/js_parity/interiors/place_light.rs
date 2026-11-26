//! `rules::interiors::place_light` against `renderer/interiors/place-light.js`. Bit for
//! bit, except the street lamps and the tongues of fire, which waver by sines and are
//! compared within the one tolerance.

use fixture_support::{Fixture, JsValue};
use rules::interiors::place_light::{
  LAMP_GLOW, ROOM_PANE_DAY, ROOM_PANE_NIGHT, STREET_PANE_DAY, STREET_PANE_NIGHT, door_daylight,
  fires_fed, folk_daylight, is_flame, smoke_fires, street_lamp, sun_pool, tongue_shape,
  tongue_size, window_glow,
};

/// Cases in each group of `place-light.json`, as the generator reports them.
const FIRES_FED_CASES: usize = 42;
/// See [`FIRES_FED_CASES`].
const FOLK_DAYLIGHT_CASES: usize = 128;
/// See [`FIRES_FED_CASES`].
const SMOKE_FIRES_CASES: usize = 21;
/// See [`FIRES_FED_CASES`].
const IS_FLAME_CASES: usize = 11;
/// See [`FIRES_FED_CASES`].
const TONGUE_SIZE_CASES: usize = 11;
/// See [`FIRES_FED_CASES`].
const WINDOW_GLOW_CASES: usize = 336;
/// See [`FIRES_FED_CASES`].
const DOOR_DAYLIGHT_CASES: usize = 64;
/// See [`FIRES_FED_CASES`].
const SUN_POOL_CASES: usize = 320;
/// See [`FIRES_FED_CASES`].
const STREET_LAMP_CASES: usize = 147;
/// See [`FIRES_FED_CASES`].
const TONGUE_SHAPE_CASES: usize = 144;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("place-light").group_names(),
    [
      "doorDaylight",
      "firesFed",
      "folkDaylight",
      "isFlame",
      "smokeFires",
      "streetLamp",
      "sunPool",
      "tongueShape",
      "tongueSize",
      "windowGlow"
    ]
  );
}

#[test]
fn the_colours_are_the_javascript_ones() {
  let constants = Fixture::tracked("place-light").extra("constants");

  for (name, value) in [
    ("LAMP_GLOW", LAMP_GLOW),
    ("STREET_PANE_DAY", STREET_PANE_DAY),
    ("STREET_PANE_NIGHT", STREET_PANE_NIGHT),
    ("ROOM_PANE_DAY", ROOM_PANE_DAY),
    ("ROOM_PANE_NIGHT", ROOM_PANE_NIGHT),
  ] {
    assert_eq!(constants.field(name).text(), value, "{name}");
  }
}

#[test]
fn fires_smoke_and_windows_follow_the_hour_the_same() {
  let fixture = Fixture::tracked("place-light");

  fixture.check("firesFed", FIRES_FED_CASES, |args| {
    fires_fed(args[0].boolean(), args[1].number()).into()
  });
  fixture.check("smokeFires", SMOKE_FIRES_CASES, |args| {
    smoke_fires(args[0].number()).into()
  });
  fixture.check("windowGlow", WINDOW_GLOW_CASES, |args| {
    window_glow(args[0].boolean(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn rain_and_cloud_dim_the_place_the_same() {
  let fixture = Fixture::tracked("place-light");

  fixture.check("folkDaylight", FOLK_DAYLIGHT_CASES, |args| {
    folk_daylight(args[0].number(), args[1].number(), args[2].boolean()).into()
  });
  fixture.check("doorDaylight", DOOR_DAYLIGHT_CASES, |args| {
    door_daylight(args[0].number(), args[1].number()).into()
  });
  fixture.check("sunPool", SUN_POOL_CASES, |args| {
    sun_pool(
      args[0].number(),
      args[1].number(),
      args[2].number(),
      args[3].number(),
    )
    .into()
  });
}

#[test]
fn the_same_lights_are_flames_and_as_big() {
  let fixture = Fixture::tracked("place-light");

  fixture.check("isFlame", IS_FLAME_CASES, |args| {
    is_flame(args[0].text()).into()
  });
  fixture.check("tongueSize", TONGUE_SIZE_CASES, |args| {
    tongue_size(args[0].number()).into()
  });
}

#[test]
fn lamps_and_tongues_of_fire_waver_the_same() {
  let fixture = Fixture::tracked("place-light");

  fixture.check_close("streetLamp", STREET_LAMP_CASES, |args| {
    street_lamp(args[0].number(), args[1].number(), args[2].number()).into()
  });
  fixture.check_close("tongueShape", TONGUE_SHAPE_CASES, |args| {
    let shape = tongue_shape(
      args[0].number(),
      args[1].number(),
      args[2].number(),
      args[3].number(),
    );

    JsValue::object([
      ("wide", shape.wide.into()),
      ("tall", shape.tall.into()),
      ("lean", shape.lean.into()),
    ])
  });
}
