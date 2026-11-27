//! `rules::wet_ground` against `renderer/terrain/wet-ground.js`. How much of the gap a
//! frame closes goes through `Math.exp`, so the answers are compared within the one
//! tolerance; the figures are bit for bit.

use fixture_support::Fixture;
use rules::day_clock::HOUR_SECONDS;
use rules::wet_ground::{
  DRY_SECONDS, DRYING_HOURS, SOAK_SECONDS, WET_DARKER, WET_SMOOTHER, wetness_after,
};

/// One frame at sixty a second, in seconds.
const FRAME: f64 = 1.0 / 60.0;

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
    ("DRY_SECONDS", DRY_SECONDS),
    ("DRYING_HOURS", DRYING_HOURS),
    ("WORLD_HOUR_SECONDS", HOUR_SECONDS),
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
fn the_ground_soaks_and_dries_as_the_browser_version_does() {
  Fixture::tracked("weather-wet-ground").check_close("wetnessAfter", WETNESS_CASES, |args| {
    wetness_after(args[0].number(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn rain_soaks_the_ground_in_moments_and_it_dries_over_minutes() {
  // Two seconds of heavy rain on dry ground leave it more than half soaked...
  let mut wetness = 0.0;

  for _ in 0..120 {
    wetness = wetness_after(wetness, 1.0, FRAME);
  }

  assert!(wetness > 0.5, "{wetness}");

  // ...and once the rain stops, soaked ground is still more than half wet after a minute
  // and less than a tenth wet after three hours of the world's clock.
  let dry_for = |seconds: f64| {
    let (mut wetness, mut gone) = (1.0, 0.0);

    while gone < seconds {
      wetness = wetness_after(wetness, 0.0, FRAME);
      gone += FRAME;
    }

    wetness
  };

  assert!(dry_for(HOUR_SECONDS / 2.0) > 0.5);
  assert!(dry_for(3.0 * HOUR_SECONDS) < 0.1);
}
