//! `rules::weather::Rainfall` against `renderer/weather/rainfall.js`.
//!
//! Snow and dust wander by `Math.sin` and a streak leans by `Math.sin` and `Math.cos`, so
//! the runs and the lean are compared within the one tolerance. A drop's place in its box
//! is kept as a single float in both versions, which rounds away a difference in the last
//! place of a sine, so nothing drifts over a run. Where the drops start, what falls and
//! how many are bit for bit.

use fixture_support::{Fixture, JsValue};
use rules::color::hex_text;
use rules::weather::{
  DROP_COUNT, DROP_SEED, DUST_SHOWS_FROM, FALL_BELOW_EYE, FALL_HEIGHT, FALL_REACH, FULL_SIZE_FROM,
  FallKind, Rainfall, STREAK_LEAN, WIND_SLANT, drop_count, streak_lean, what_falls,
};

/// Cases in the `whatFalls` group of `weather-rainfall.json`.
const WHAT_FALLS_CASES: usize = 264;
/// Cases in the `dropCount` group.
const DROP_COUNT_CASES: usize = 58;
/// Cases in the `streakLean` group.
const STREAK_LEAN_CASES: usize = 136;
/// Cases in the `offsets` group.
const OFFSETS_CASES: usize = 1;
/// Scripted runs in the `runs` group.
const RUNS: usize = 3;

/// A count as the number a fixture holds.
fn counted(count: usize) -> JsValue {
  f64::from(u32::try_from(count).unwrap()).into()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("weather-rainfall").group_names(),
    ["dropCount", "offsets", "runs", "streakLean", "whatFalls"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("weather-rainfall").extra("constants");

  for (name, value) in [
    ("DUST_SHOWS_FROM", DUST_SHOWS_FROM),
    ("FALL_BELOW_EYE", FALL_BELOW_EYE),
    ("FALL_HEIGHT", FALL_HEIGHT),
    ("FALL_REACH", FALL_REACH),
    ("FULL_SIZE_FROM", FULL_SIZE_FROM),
    ("STREAK_LEAN", STREAK_LEAN),
    ("WIND_SLANT", WIND_SLANT),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }

  assert_eq!(
    usize::try_from(constants.field("DROP_COUNT").count()).unwrap(),
    DROP_COUNT
  );
  assert_eq!(constants.field("DROP_SEED").count(), DROP_SEED);

  for kind in FallKind::ALL {
    let listed = constants.field("FALL_KINDS").field(kind.name());
    let look = kind.look();

    assert_eq!(
      ["width", "length", "speed", "drift", "gust", "opacity"]
        .map(|part| listed.field(part).number().to_bits()),
      [
        look.width,
        look.length,
        look.speed,
        look.drift,
        look.gust,
        look.opacity
      ]
      .map(f64::to_bits),
      "{}",
      kind.name()
    );
    assert_eq!(listed.field("color").text(), hex_text(look.color));
  }
}

#[test]
fn the_same_thing_falls_as_hard() {
  Fixture::tracked("weather-rainfall").check("whatFalls", WHAT_FALLS_CASES, |args| {
    let falls = what_falls(
      args[0].number(),
      args[1].number(),
      args[2].boolean(),
      args[3].boolean(),
    );

    JsValue::object([
      ("kind", falls.kind.name().into()),
      ("amount", falls.amount.into()),
    ])
  });
}

#[test]
fn as_many_drops_are_in_the_air() {
  Fixture::tracked("weather-rainfall").check("dropCount", DROP_COUNT_CASES, |args| {
    counted(drop_count(args[0].number()))
  });
}

#[test]
fn a_streak_leans_the_same() {
  Fixture::tracked("weather-rainfall").check_close("streakLean", STREAK_LEAN_CASES, |args| {
    streak_lean(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn every_drop_starts_in_the_same_place() {
  Fixture::tracked("weather-rainfall").check("offsets", OFFSETS_CASES, |_| {
    Rainfall::new()
      .offsets()
      .iter()
      .flatten()
      .map(|&offset| JsValue::from(f64::from(offset)))
      .collect()
  });
}

#[test]
fn drops_fall_blow_and_wrap_round_the_eye_the_same() {
  Fixture::tracked("weather-rainfall").check_close("runs", RUNS, |args| {
    let record_every = usize::try_from(args[1].count()).unwrap();
    let mut rain = Rainfall::new();

    args[0]
      .list()
      .iter()
      .map(|step| {
        let step = step.list();
        let kind = FallKind::ALL[usize::try_from(step[4].count()).unwrap()];
        let eye = [step[1].number(), step[2].number(), step[3].number()];
        let shown = rain.update(
          step[0].number(),
          eye,
          kind,
          step[5].number(),
          step[6].number(),
        );
        let count = shown.len();
        let drops: JsValue = shown
          .iter()
          .enumerate()
          .filter(|(drop, _)| drop % record_every == 0 || drop + 1 == count)
          .map(|(drop, shown)| {
            std::iter::once(counted(drop))
              .chain([shown.x, shown.y, shown.z, shown.size].map(JsValue::from))
              .collect::<JsValue>()
          })
          .collect();

        [counted(count), drops].into_iter().collect::<JsValue>()
      })
      .collect()
  });
}
