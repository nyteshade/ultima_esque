//! `rules::grass` sway figures and functions against `renderer/grass/grass-sway.js`.
//!
//! The steps themselves run on the GPU in both versions; the fixture holds the figures
//! and the plain functions that say what the shader works out. All are bit for bit but
//! the gust, which is two sines and is compared within the one tolerance of
//! `Fixture::check_close`.

use fixture_support::{Fixture, JsValue};
use rules::grass::{
  BLADE_HEIGHT, FADE_FROM, GUST_IN_STILL_AIR, GUST_PER_WIND, GUST_REACH, QUICK_GUST, SLOW_GUST,
  SLOW_GUST_SHARE, TREAD_EDGE, TREAD_PRESS, TREAD_PUSH, WIND_LEAN, blade_bend, grass_fade,
  grass_gust, grass_push, grass_sway, grass_tread,
};

/// Cases in the `grassFade` group of `grass.json`, as `npm run fixtures` reports them.
const FADE_CASES: usize = 159;
/// Cases in the `bladeBend` group.
const BEND_CASES: usize = 176;
/// Cases in the `grassGust` group.
const GUST_CASES: usize = 180;
/// Cases in the `grassSway` group.
const SWAY_CASES: usize = 216;
/// Cases in the `grassTread` group.
const TREAD_CASES: usize = 234;
/// Cases in the `grassPush` group.
const PUSH_CASES: usize = 225;

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("grass").extra("constants");
  let of = |name: &str, part: &str| constants.field(name).field(part).number();
  let edge = constants.field("TREAD_EDGE").list();

  for (name, value, listed) in [
    (
      "BLADE_HEIGHT",
      BLADE_HEIGHT,
      constants.field("BLADE_HEIGHT").number(),
    ),
    (
      "FADE_FROM",
      FADE_FROM,
      constants.field("FADE_FROM").number(),
    ),
    ("QUICK_GUST.rate", QUICK_GUST[0], of("QUICK_GUST", "rate")),
    ("QUICK_GUST.east", QUICK_GUST[1], of("QUICK_GUST", "east")),
    ("QUICK_GUST.south", QUICK_GUST[2], of("QUICK_GUST", "south")),
    ("SLOW_GUST.rate", SLOW_GUST[0], of("SLOW_GUST", "rate")),
    ("SLOW_GUST.east", SLOW_GUST[1], of("SLOW_GUST", "east")),
    (
      "SLOW_GUST_SHARE",
      SLOW_GUST_SHARE,
      constants.field("SLOW_GUST_SHARE").number(),
    ),
    ("GUST_REACH.east", GUST_REACH[0], of("GUST_REACH", "east")),
    ("GUST_REACH.south", GUST_REACH[1], of("GUST_REACH", "south")),
    (
      "GUST_PER_WIND",
      GUST_PER_WIND,
      constants.field("GUST_PER_WIND").number(),
    ),
    (
      "GUST_IN_STILL_AIR",
      GUST_IN_STILL_AIR,
      constants.field("GUST_IN_STILL_AIR").number(),
    ),
    ("WIND_LEAN.east", WIND_LEAN[0], of("WIND_LEAN", "east")),
    ("WIND_LEAN.south", WIND_LEAN[1], of("WIND_LEAN", "south")),
    ("TREAD_EDGE[0]", TREAD_EDGE[0], edge[0].number()),
    ("TREAD_EDGE[1]", TREAD_EDGE[1], edge[1].number()),
    (
      "TREAD_PUSH",
      TREAD_PUSH,
      constants.field("TREAD_PUSH").number(),
    ),
    (
      "TREAD_PRESS",
      TREAD_PRESS,
      constants.field("TREAD_PRESS").number(),
    ),
  ] {
    assert_eq!(value.to_bits(), listed.to_bits(), "{name}");
  }
}

#[test]
fn grass_fades_out_toward_the_radius_the_same() {
  Fixture::tracked("grass").check("grassFade", FADE_CASES, |args| {
    grass_fade(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn a_blade_bends_most_at_its_tip_the_same() {
  Fixture::tracked("grass").check("bladeBend", BEND_CASES, |args| {
    blade_bend(args[0].number(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn the_wind_gusts_the_same_at_a_place_and_a_moment() {
  Fixture::tracked("grass").check_close("grassGust", GUST_CASES, |args| {
    grass_gust(args[0].number(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn the_wind_moves_a_blade_as_far() {
  Fixture::tracked("grass").check("grassSway", SWAY_CASES, |args| {
    grass_sway(args[0].number(), args[1].number(), args[2].number())
      .into_iter()
      .map(JsValue::from)
      .collect()
  });
}

#[test]
fn grass_is_trodden_as_flat_as_near_the_feet() {
  Fixture::tracked("grass").check("grassTread", TREAD_CASES, |args| {
    grass_tread(args[0].number(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn trodden_grass_is_pushed_as_far_from_the_feet_and_pressed_as_far_down() {
  Fixture::tracked("grass").check("grassPush", PUSH_CASES, |args| {
    grass_push([args[0].number(), args[1].number()], args[2].number())
      .into_iter()
      .map(JsValue::from)
      .collect()
  });
}
