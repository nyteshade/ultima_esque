//! `rules::weather`'s rainbow against `renderer/weather/rainbow-bow.js`.
//!
//! The radii of the bow's edges go through `Math.tan`, so they are compared within the
//! one tolerance; everything else is bit for bit.

use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::weather::{
  BOW_BANDS, BOW_EDGE, BOW_INNER_DEGREES, BOW_OPACITY, BOW_OUTER_DEGREES, BOW_REACH, BOW_RINGS,
  BOW_SHOWS_FROM, SHOWER_LINGERS, SUN_BELOW, bow_color, bow_edges, bow_glow, bow_middle,
  bow_strength, showers_after,
};

/// Cases in the `edges` group of `weather-rainbow.json`.
const EDGES_CASES: usize = 1;
/// Cases in the `showersAfter` group.
const SHOWERS_CASES: usize = 388;
/// Cases in the `bowStrength` group.
const STRENGTH_CASES: usize = 2120;
/// Cases in the `bowColor` group.
const COLOR_CASES: usize = 124;
/// Cases in the `bowMiddle` group.
const MIDDLE_CASES: usize = 104;
/// Cases in the `bowGlow` group.
const GLOW_CASES: usize = 54;

/// Three numbers of a fixture's list.
fn triple(value: &JsValue) -> [f64; 3] {
  let list = value.list();

  [list[0].number(), list[1].number(), list[2].number()]
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("weather-rainbow").group_names(),
    [
      "bowColor",
      "bowGlow",
      "bowMiddle",
      "bowStrength",
      "edges",
      "showersAfter"
    ]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("weather-rainbow").extra("constants");

  for (name, value) in [
    ("BOW_INNER_DEGREES", BOW_INNER_DEGREES),
    ("BOW_OPACITY", BOW_OPACITY),
    ("BOW_OUTER_DEGREES", BOW_OUTER_DEGREES),
    ("BOW_REACH", BOW_REACH),
    ("BOW_SHOWS_FROM", BOW_SHOWS_FROM),
    ("SHOWER_LINGERS", SHOWER_LINGERS),
    ("SUN_BELOW", SUN_BELOW),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }

  assert_eq!(constants.field("BOW_RINGS").count(), BOW_RINGS);
  assert_eq!(constants.field("BOW_EDGE").text(), hex_text(BOW_EDGE));

  let bands: Vec<&str> = constants
    .field("BOW_BANDS")
    .list()
    .iter()
    .map(JsValue::text)
    .collect();

  assert_eq!(bands, BOW_BANDS.map(hex_text));
}

#[test]
fn the_bow_is_as_wide() {
  Fixture::tracked("weather-rainbow").check_close("edges", EDGES_CASES, |_| {
    bow_edges().into_iter().map(JsValue::from).collect()
  });
}

#[test]
fn a_shower_is_remembered_as_long() {
  Fixture::tracked("weather-rainbow").check("showersAfter", SHOWERS_CASES, |args| {
    showers_after(args[0].number(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn a_rainbow_stands_when_and_as_bright() {
  Fixture::tracked("weather-rainbow").check("bowStrength", STRENGTH_CASES, |args| {
    bow_strength(
      args[0].number(),
      args[1].number(),
      args[2].number(),
      args[3].number(),
      args[4].boolean(),
    )
    .into()
  });
}

#[test]
fn the_bow_has_the_same_colours_across_it() {
  Fixture::tracked("weather-rainbow").check("bowColor", COLOR_CASES, |args| {
    hex_text(bow_color(args[0].number())).as_str().into()
  });
}

#[test]
fn the_bow_stands_opposite_the_sun() {
  Fixture::tracked("weather-rainbow").check("bowMiddle", MIDDLE_CASES, |args| {
    bow_middle(triple(&args[0]), triple(&args[1]))
      .into_iter()
      .map(JsValue::from)
      .collect()
  });
}

#[test]
fn the_bow_shows_for_the_same_strengths() {
  Fixture::tracked("weather-rainbow").check("bowGlow", GLOW_CASES, |args| {
    let glow = bow_glow(args[0].number());

    JsValue::object([
      ("visible", glow.visible.into()),
      ("opacity", glow.opacity.into()),
    ])
  });
}
