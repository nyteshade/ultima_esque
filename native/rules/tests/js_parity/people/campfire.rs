//! `rules::people` campfire against `renderer/people/campfire-burn.js`.
//!
//! A fire flares by two sines and burns a sine and a cosine in front of its owner, so
//! `fireFlare` and `firePlace` are compared within the one tolerance of
//! `Fixture::check_close`. The rest is plain arithmetic and is held bit for bit.

use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::people::{
  EARSHOT, FIRE_AHEAD, FIRE_LIGHT, FIRE_LIGHT_COLOR, FIRE_LIGHT_DECAY, FIRE_LIGHT_REACH,
  FLAME_COLOR, fire_fed, fire_flare, fire_heard, fire_light, fire_place, flame_size,
};

/// Cases in the `fireFlare` group of `campfire.json`, as the generator reports them.
const FIRE_FLARE_CASES: usize = 180;
/// Cases in the `fireFed` group.
const FIRE_FED_CASES: usize = 124;
/// Cases in the `fireLight` group.
const FIRE_LIGHT_CASES: usize = 65;
/// Cases in the `flameSize` group.
const FLAME_SIZE_CASES: usize = 65;
/// Cases in the `firePlace` group.
const FIRE_PLACE_CASES: usize = 172;
/// Cases in the `fireHeard` group.
const FIRE_HEARD_CASES: usize = 118;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("campfire").group_names(),
    [
      "fireFed",
      "fireFlare",
      "fireHeard",
      "fireLight",
      "firePlace",
      "flameSize"
    ]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("campfire").extra("constants");

  assert_eq!(
    constants.field("FIRE_LIGHT_COLOR").text(),
    hex_text(FIRE_LIGHT_COLOR)
  );
  assert_eq!(constants.field("FLAME_COLOR").text(), hex_text(FLAME_COLOR));

  for (name, value) in [
    ("FIRE_LIGHT", FIRE_LIGHT),
    ("FIRE_LIGHT_REACH", FIRE_LIGHT_REACH),
    ("FIRE_LIGHT_DECAY", FIRE_LIGHT_DECAY),
    ("EARSHOT", EARSHOT),
    ("FIRE_AHEAD", FIRE_AHEAD),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

#[test]
fn a_fire_flares_the_same_from_moment_to_moment() {
  Fixture::tracked("campfire").check_close("fireFlare", FIRE_FLARE_CASES, |args| {
    fire_flare(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn a_fire_burns_down_overnight_and_gutters_in_rain_the_same() {
  Fixture::tracked("campfire").check("fireFed", FIRE_FED_CASES, |args| {
    fire_fed(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn a_fire_is_as_bright() {
  Fixture::tracked("campfire").check("fireLight", FIRE_LIGHT_CASES, |args| {
    fire_light(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn a_flame_is_as_large() {
  Fixture::tracked("campfire").check("flameSize", FLAME_SIZE_CASES, |args| {
    flame_size(args[0].number(), args[1].number())
      .into_iter()
      .map(JsValue::from)
      .collect()
  });
}

#[test]
fn a_fire_burns_in_the_same_place_before_its_owner() {
  Fixture::tracked("campfire").check_close("firePlace", FIRE_PLACE_CASES, |args| {
    fire_place(args[0].number(), args[1].number(), args[2].number())
      .into_iter()
      .map(JsValue::from)
      .collect()
  });
}

#[test]
fn a_fire_is_heard_as_far_off() {
  Fixture::tracked("campfire").check("fireHeard", FIRE_HEARD_CASES, |args| {
    fire_heard(args[0].number()).into()
  });
}
