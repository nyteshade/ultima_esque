//! `rules::models::lamp_glow` against `renderer/models/lamp-glow.js`, and against what
//! three.js makes of its colours.
//!
//! The glow has no transcendental in it. The colours are made linear by the sRGB curve,
//! which goes through `Math.pow`; every answer in this fixture has JavaScript's bits all
//! the same (measured with Node 26.12 on macOS arm64) and is held to them. If another
//! platform's `pow` differs in the last place, compare the two colour groups with
//! `Fixture::check_close`.

use super::land_values::rgb;
use fixture_support::Fixture;
use rules::color::srgb_to_linear;
use rules::interiors::hours::abed;
use rules::models::lamp_glow::{FLAME, glass_color, lamp_glow, window_glow};

/// Cases in the `lampGlow` and `glassColor` groups of `lamp-glow.json`.
const DAY_CASES: usize = 11;
/// Cases in the `windowGlow` group.
const WINDOW_GLOW_CASES: usize = 99;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("lamp-glow").group_names(),
    ["flame", "glassColor", "lampGlow", "windowGlow"]
  );
}

#[test]
fn lamp_glow_lights_the_lamps_as_brightly() {
  Fixture::tracked("lamp-glow").check("lampGlow", DAY_CASES, |args| {
    lamp_glow(args[0].number()).into()
  });
}

#[test]
fn window_glow_darkens_the_windows_as_the_household_goes_to_bed() {
  Fixture::tracked("lamp-glow").check("windowGlow", WINDOW_GLOW_CASES, |args| {
    window_glow(lamp_glow(args[0].number()), abed(args[1].number())).into()
  });
}

#[test]
fn glass_color_is_the_colour_three_js_blends() {
  Fixture::tracked("lamp-glow").check("glassColor", DAY_CASES, |args| {
    rgb(glass_color(args[0].number()))
  });
}

#[test]
fn the_flame_is_the_colour_three_js_reads() {
  Fixture::tracked("lamp-glow").check("flame", 1, |_| rgb(srgb_to_linear(FLAME)));
}
