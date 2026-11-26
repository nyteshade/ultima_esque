//! `rules::weather::Weather` against `renderer/weather/weather.js`. How much of the gap a
//! frame closes goes through `Math.exp`, so the measures are compared within the one
//! tolerance; which kind comes next is bit for bit.

use fixture_support::{Fixture, JsValue};
use rules::atmosphere::Conditions;
use rules::weather::{
  DOWNWIND, DRY_SPARES, ODDS, PARCHED_FROM, SPELL, TURN, TURN_PACE, Weather, WeatherKind, kind_for,
  turn_share,
};
use world::rng::Mulberry32;

/// Cases in the `kindFor` group of `weather-state.json`.
const KIND_FOR_CASES: usize = 263;
/// Scripted runs in the `runs` group.
const RUNS: usize = 5;
/// Cases in the `turnShare` group.
const TURN_SHARE_CASES: usize = 8;

/// The eight measures in the order the fixture's runs list them.
fn measures(conditions: &Conditions) -> [f64; 8] {
  [
    conditions.cover,
    conditions.gray,
    conditions.sun,
    conditions.ambient,
    conditions.visibility,
    conditions.fall,
    conditions.wind,
    conditions.storm,
  ]
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("weather-state").group_names(),
    ["kindFor", "runs", "turnShare"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("weather-state").extra("constants");
  let numbers = |name: &str| -> Vec<u64> {
    constants
      .field(name)
      .list()
      .iter()
      .map(|value| value.number().to_bits())
      .collect()
  };

  for kind in WeatherKind::ALL {
    let settled = constants.field("WEATHER").field(kind.name());
    let named = [
      "cover",
      "gray",
      "sun",
      "ambient",
      "visibility",
      "fall",
      "wind",
      "storm",
    ]
    .map(|measure| settled.field(measure).number().to_bits());

    assert_eq!(
      measures(&kind.conditions()).map(f64::to_bits),
      named,
      "{}",
      kind.name()
    );
  }

  assert_eq!(numbers("SPELL"), SPELL.map(f64::to_bits));
  assert_eq!(numbers("ODDS"), ODDS.map(f64::to_bits));

  for (name, value) in [
    ("TURN", TURN),
    ("TURN_PACE", TURN_PACE),
    ("DRY_SPARES", DRY_SPARES),
    ("PARCHED_FROM", PARCHED_FROM),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }

  let downwind = constants.field("DOWNWIND");

  assert_eq!(
    [DOWNWIND.x, DOWNWIND.z].map(f64::to_bits),
    ["x", "z"].map(|part| downwind.field(part).number().to_bits())
  );
}

#[test]
fn the_weather_changes_by_itself_to_the_kind_the_odds_give() {
  Fixture::tracked("weather-state").check("kindFor", KIND_FOR_CASES, |args| {
    let kind = kind_for(args[0].number());
    let place = WeatherKind::ALL
      .iter()
      .position(|&other| other == kind)
      .unwrap();

    f64::from(u32::try_from(place).unwrap()).into()
  });
}

#[test]
fn the_weather_holds_turns_and_eases_frame_by_frame_the_same() {
  Fixture::tracked("weather-state").check_close("runs", RUNS, |args| {
    let mut generator = Mulberry32::new(args[0].count());
    let mut random = || generator.next_f64();
    let mut weather = Weather::new();
    // How many frames of the same length and dryness each step of the script is.
    let repeat = args[1].count();

    args[2]
      .list()
      .iter()
      .map(|step| {
        let step = step.list();

        if step[2].boolean() {
          weather.next(&mut random);
        }

        let mut now = weather.update(step[0].number(), step[1].number(), &mut random);

        for _ in 1..repeat {
          now = weather.update(step[0].number(), step[1].number(), &mut random);
        }

        // By their bits, since a measure that is not a number is not equal to itself.
        assert_eq!(
          measures(&now).map(f64::to_bits),
          measures(&weather.conditions()).map(f64::to_bits)
        );

        std::iter::once(JsValue::from(weather.name()))
          .chain(measures(&now).map(JsValue::from))
          .collect::<JsValue>()
      })
      .collect()
  });
}

#[test]
fn a_frame_closes_the_same_share_of_the_gap() {
  Fixture::tracked("weather-state").check_close("turnShare", TURN_SHARE_CASES, |args| {
    turn_share(args[0].number()).into()
  });
}

#[test]
fn a_frame_that_is_not_a_finite_length_leaves_the_weather_as_it_was() {
  for length in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.5] {
    let mut random = || 0.5;
    let mut weather = Weather::new();

    weather.next(&mut random);

    let before = weather.update(1.0 / 60.0, 0.0, &mut random);
    let after = weather.update(length, 0.0, &mut random);

    assert_eq!(
      measures(&after).map(f64::to_bits),
      measures(&before).map(f64::to_bits),
      "a frame of {length} s"
    );

    let next = weather.update(1.0 / 60.0, 0.0, &mut random);

    assert!(next.cover > before.cover, "the cloud builds again");
  }
}

#[test]
fn the_weather_turns_the_same_way_whatever_the_frame_rate() {
  /// The most two frame rates may differ by after the same time: sums of a few hundred
  /// steps, each rounded in its last place (about 1e-16), stay far inside this.
  const SAME_WEATHER: f64 = 1e-9;

  let turned = |rate: u32| {
    let mut random = || 0.5;
    let mut weather = Weather::new();

    for _ in 0..3 {
      weather.next(&mut random);
    }

    // Three seconds of the storm coming on.
    for _ in 0..rate * 3 {
      weather.update(1.0 / f64::from(rate), 0.0, &mut random);
    }

    measures(&weather.conditions())
  };
  let at_sixty = turned(60);

  for rate in [10, 30, 120] {
    for (other, sixty) in turned(rate).iter().zip(at_sixty) {
      assert!((other - sixty).abs() < SAME_WEATHER, "at {rate} a second");
    }
  }
}
