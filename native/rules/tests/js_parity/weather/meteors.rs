//! `rules::weather::ShootingStars` against `renderer/weather/shooting-star.js`.
//!
//! Where a streak starts, its run, its place and its brightness go through `Math.sin`
//! and `Math.cos`, so the nights are compared within the one tolerance. When a streak
//! comes is sums and products of draws, and nothing that goes through sine feeds back
//! into it, so nothing drifts over a night.

use fixture_support::{Fixture, JsValue};
use rules::weather::{
  FIRST_STAR_WAIT, NIGHT_FROM, STAR_LIFE, STAR_REACH, STAR_RUN, STAR_WAIT, STAR_WAIT_RANGE,
  STREAK_LENGTH, STREAK_OPACITY, STREAK_WIDTH, ShootingStars, starry_night,
};
use world::rng::Mulberry32;

/// Cases in the `starryNight` group of `weather-meteors.json`.
const STARRY_NIGHT_CASES: usize = 172;
/// Scripted nights in the `nights` group.
const NIGHTS: usize = 6;

/// Three numbers as a fixture lists them.
fn listed(numbers: [f64; 3]) -> JsValue {
  numbers.into_iter().map(JsValue::from).collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("weather-meteors").group_names(),
    ["nights", "starryNight"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("weather-meteors").extra("constants");

  for (name, value) in [
    ("FIRST_STAR_WAIT", FIRST_STAR_WAIT),
    ("NIGHT_FROM", NIGHT_FROM),
    ("STAR_LIFE", STAR_LIFE),
    ("STAR_REACH", STAR_REACH),
    ("STAR_RUN", STAR_RUN),
    ("STAR_WAIT", STAR_WAIT),
    ("STAR_WAIT_RANGE", STAR_WAIT_RANGE),
    ("STREAK_LENGTH", STREAK_LENGTH),
    ("STREAK_OPACITY", STREAK_OPACITY),
    ("STREAK_WIDTH", STREAK_WIDTH),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

#[test]
fn the_sky_is_as_dark_and_clear() {
  Fixture::tracked("weather-meteors").check("starryNight", STARRY_NIGHT_CASES, |args| {
    starry_night(args[0].number(), args[1].number(), args[2].boolean()).into()
  });
}

#[test]
fn shooting_stars_come_start_run_and_fade_the_same_through_every_night() {
  Fixture::tracked("weather-meteors").check_close("nights", NIGHTS, |args| {
    let mut generator = Mulberry32::new(args[0].count());
    let mut random = || generator.next_f64();
    let mut stars = ShootingStars::new();
    let eye = {
      let eye = args[2].list();

      [eye[0].number(), eye[1].number(), eye[2].number()]
    };

    args[1]
      .list()
      .iter()
      .enumerate()
      .filter_map(|(frame, step)| {
        let step = step.list();
        let star = stars.update(step[0].number(), step[1].number(), &mut random);

        star.visible.then(|| {
          [
            JsValue::from(f64::from(u32::try_from(frame).unwrap())),
            listed(star.start),
            listed(star.path),
            star.done.into(),
            star.opacity.into(),
            listed(star.place(eye)),
          ]
          .into_iter()
          .collect::<JsValue>()
        })
      })
      .collect()
  });
}
