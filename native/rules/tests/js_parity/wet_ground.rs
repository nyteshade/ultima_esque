//! `rules::wet_ground` against `renderer/terrain/wet-ground.js`. How much of the gap a
//! frame closes goes through `Math.exp`, so the answers are compared within the one
//! tolerance; the figures are bit for bit.

use fixture_support::Fixture;
use rules::wet_ground::{SOAK_SECONDS, WET_DARKER, WET_SMOOTHER, wetness_after};

/// Cases in the `wetnessAfter` group of `weather-wet-ground.json`.
const WETNESS_CASES: usize = 560;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("weather-wet-ground").group_names(),
    ["wetnessAfter"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("weather-wet-ground").extra("constants");

  for (name, value) in [
    ("SOAK_SECONDS", SOAK_SECONDS),
    ("WET_DARKER", WET_DARKER),
    ("WET_SMOOTHER", WET_SMOOTHER),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

#[test]
fn the_ground_soaks_and_dries_the_same() {
  Fixture::tracked("weather-wet-ground").check_close("wetnessAfter", WETNESS_CASES, |args| {
    wetness_after(args[0].number(), args[1].number(), args[2].number()).into()
  });
}
