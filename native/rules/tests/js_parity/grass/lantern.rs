//! `rules::lantern` against `renderer/lantern-light.js`.
//!
//! The flicker is two sines of a time that may be a year of milliseconds, so the
//! strength is compared within the one tolerance of `Fixture::check_close`. The place is
//! bit for bit.

use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::lantern::{
  FLICKER, FLICKER_RATES, LANTERN_COLOR, LANTERN_DECAY, LANTERN_FULL, LANTERN_HEIGHT,
  LANTERN_REACH, lantern_place, lantern_strength,
};

/// Cases in the `lanternPlace` group of `lantern.json`, as `npm run fixtures` reports
/// them.
const PLACE_CASES: usize = 361;
/// Cases in the `lanternStrength` group.
const STRENGTH_CASES: usize = 717;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("lantern").group_names(),
    ["lanternPlace", "lanternStrength"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("lantern").extra("constants");
  let rates = constants.field("FLICKER_RATES").list();

  assert_eq!(
    constants.field("LANTERN_COLOR").text(),
    hex_text(LANTERN_COLOR)
  );

  for (name, value, listed) in [
    (
      "LANTERN_FULL",
      LANTERN_FULL,
      constants.field("LANTERN_FULL"),
    ),
    (
      "LANTERN_REACH",
      LANTERN_REACH,
      constants.field("LANTERN_REACH"),
    ),
    (
      "LANTERN_DECAY",
      LANTERN_DECAY,
      constants.field("LANTERN_DECAY"),
    ),
    (
      "LANTERN_HEIGHT",
      LANTERN_HEIGHT,
      constants.field("LANTERN_HEIGHT"),
    ),
    ("FLICKER", FLICKER, constants.field("FLICKER")),
    ("FLICKER_RATES[0]", FLICKER_RATES[0], &rates[0]),
    ("FLICKER_RATES[1]", FLICKER_RATES[1], &rates[1]),
  ] {
    assert_eq!(value.to_bits(), listed.number().to_bits(), "{name}");
  }
}

#[test]
fn the_light_hangs_at_the_same_height_above_the_feet() {
  Fixture::tracked("lantern").check("lanternPlace", PLACE_CASES, |args| {
    lantern_place([args[0].number(), args[1].number(), args[2].number()])
      .into_iter()
      .map(JsValue::from)
      .collect()
  });
}

#[test]
fn the_flame_is_as_strong_and_flickers_the_same() {
  Fixture::tracked("lantern").check_close("lanternStrength", STRENGTH_CASES, |args| {
    lantern_strength(args[0].number(), args[1].number()).into()
  });
}
