//! The weather of a run: settled as the command line asks, held or let run, what falls
//! where, lightning and its thunder, the lights of the sky, and what a frame draws of it.

use game::{Standpoint, WeatherOptions, WeatherRun};
use render::{Camera, SceneAir, SceneSmoke};
use rules::atmosphere::{Air, Conditions};
use rules::daylight::Daylight;
use rules::fog::Fog;
use rules::weather::{FIRST_WAIT, FallKind, WeatherKind};

use super::meridian::meridian;

/// Out in open, rainy country at a middling latitude, above the sea.
const OUT_IN_THE_OPEN: Standpoint = Standpoint {
  distance_meters: 14.0,
  behind_meters: 14.0,
  dry: 0.0,
  freezing: false,
  latitude: 0.3,
  under_sea: false,
  under_roof: false,
};

/// One frame at sixty a second.
const FRAME: f64 = 1.0 / 60.0;

/// The eye, in meters east, up and south.
const EYE: [f64; 3] = [2000.0, 40.0, 3000.0];

/// The weather `--weather kind` asks for, with the rest of its options as given.
fn settled(kind: WeatherKind, change: impl FnOnce(&mut WeatherOptions)) -> WeatherOptions {
  let mut options = WeatherOptions {
    start: kind,
    ..WeatherOptions::default()
  };

  change(&mut options);

  options
}

/// The light at `hour` with the weather's measures, as a frame is drawn under it.
fn air_at(hour: f64, weather: &WeatherRun) -> SceneAir {
  let daylight = Daylight::at(hour, 3.0);
  let now = weather.now();
  let air = Air::under(&daylight, &now.conditions, now.flash, 0.0);

  SceneAir {
    daylight,
    air,
    gray: now.conditions.gray,
    fog: Fog {
      near_meters: 100.0,
      far_meters: 900.0,
    },
    haze_color: air.haze,
    light_color: daylight.light_color,
    under_sea: false,
    view_distance_meters: 14.0,
    wind: now.conditions.wind,
    glass_color: [0.0; 3],
    window_glow: 0.0,
  }
}

/// How far apart two weathers' measures are, at most.
fn apart(a: &Conditions, b: &Conditions) -> f64 {
  [
    a.cover - b.cover,
    a.gray - b.gray,
    a.sun - b.sun,
    a.ambient - b.ambient,
    a.visibility - b.visibility,
    a.fall - b.fall,
    a.wind - b.wind,
    a.storm - b.storm,
  ]
  .iter()
  .fold(0.0, |most, gap| f64::max(most, gap.abs()))
}

#[test]
fn every_kind_of_weather_begins_settled_into_what_it_is() {
  for kind in WeatherKind::ALL {
    let weather = WeatherRun::new(&settled(kind, |_| ()), &OUT_IN_THE_OPEN);

    assert!(
      apart(&weather.now().conditions, &kind.conditions()) < 1e-4,
      "{kind:?}: {:?}",
      weather.now().conditions
    );
    assert_eq!(weather.name(), kind.name());
  }
}

#[test]
fn settled_rain_has_already_wet_the_ground_and_snow_has_not() {
  let rain = WeatherRun::new(&settled(WeatherKind::Rain, |_| ()), &OUT_IN_THE_OPEN);
  let snow = WeatherRun::new(
    &settled(WeatherKind::Rain, |_| ()),
    &Standpoint {
      freezing: true,
      ..OUT_IN_THE_OPEN
    },
  );
  let camera = Camera::new(EYE[0], EYE[1], EYE[2], 0.0, 0.0);
  let wetness = |weather: &WeatherRun| {
    weather
      .scene(
        &air_at(12.0, weather),
        &camera,
        &meridian().manifest,
        SceneSmoke::NONE,
      )
      .wetness
  };

  assert!((wetness(&rain) - WeatherKind::Rain.conditions().fall).abs() < 1e-4);
  assert_eq!(wetness(&snow).to_bits(), 0.0_f64.to_bits());
}

#[test]
fn a_held_weather_stays_and_a_free_one_turns_when_its_spell_runs_out() {
  let mut held = WeatherRun::new(
    &settled(WeatherKind::Cloudy, |options| options.hold = true),
    &OUT_IN_THE_OPEN,
  );
  let mut free = WeatherRun::new(&settled(WeatherKind::Cloudy, |_| ()), &OUT_IN_THE_OPEN);
  let daylight = Daylight::at(12.0, 3.0);
  let before = held.now().conditions;

  // Longer than the longest spell of weather, 320 s.
  held.run_ahead(400.0, &OUT_IN_THE_OPEN, &daylight, EYE);
  free.run_ahead(400.0, &OUT_IN_THE_OPEN, &daylight, EYE);

  assert_eq!(held.now().conditions, before);
  assert!(apart(&free.now().conditions, &before) > 0.0);
}

#[test]
fn weather_set_turning_has_eased_to_the_new_kind_after_its_turn() {
  let mut weather = WeatherRun::new(
    &settled(WeatherKind::Rain, |options| {
      options.then = Some(WeatherKind::Clear);
    }),
    &OUT_IN_THE_OPEN,
  );

  assert_eq!(weather.name(), "clear");
  assert!(
    (weather.now().conditions.fall - 0.7).abs() < 1e-4,
    "still raining at first"
  );

  weather.run_ahead(30.0, &OUT_IN_THE_OPEN, &Daylight::at(17.0, 3.0), EYE);

  assert!(apart(&weather.now().conditions, &Conditions::CLEAR) < 1e-3);
}

#[test]
fn rain_falls_round_the_eye_in_the_open_but_not_under_a_roof_or_the_sea() {
  let camera = Camera::new(EYE[0], EYE[1], EYE[2], 0.0, 0.0);
  let daylight = Daylight::at(12.0, 3.0);

  for (at, falls) in [
    (OUT_IN_THE_OPEN, true),
    (
      Standpoint {
        under_roof: true,
        ..OUT_IN_THE_OPEN
      },
      false,
    ),
    (
      Standpoint {
        under_sea: true,
        ..OUT_IN_THE_OPEN
      },
      false,
    ),
  ] {
    let mut weather = WeatherRun::new(&settled(WeatherKind::Rain, |_| ()), &at);

    weather.step(FRAME, &at, &daylight, EYE);

    let scene = weather.scene(
      &air_at(12.0, &weather),
      &camera,
      &meridian().manifest,
      SceneSmoke::NONE,
    );

    assert_eq!(scene.falling.is_some(), falls, "{at:?}");

    if let Some(falling) = scene.falling {
      assert_eq!(falling.look, FallKind::Rain.look());
      assert!(falling.drops.len() > 1500);
    }
  }
}

#[test]
fn snow_falls_where_it_is_freezing() {
  let camera = Camera::new(EYE[0], EYE[1], EYE[2], 0.0, 0.0);
  let cold = Standpoint {
    freezing: true,
    ..OUT_IN_THE_OPEN
  };
  let mut weather = WeatherRun::new(&settled(WeatherKind::Storm, |_| ()), &cold);

  weather.step(FRAME, &cold, &Daylight::at(12.0, 3.0), EYE);

  let scene = weather.scene(
    &air_at(12.0, &weather),
    &camera,
    &meridian().manifest,
    SceneSmoke::NONE,
  );

  assert_eq!(
    scene.falling.map(|falling| falling.look),
    Some(FallKind::Snow.look())
  );
}

#[test]
fn lightning_strikes_in_a_storm_its_thunder_is_told_and_its_bolt_is_hidden_indoors() {
  let camera = Camera::new(EYE[0], EYE[1], EYE[2], 0.0, 0.0);
  let daylight = Daylight::at(15.0, 3.0);
  let indoors = Standpoint {
    under_roof: true,
    ..OUT_IN_THE_OPEN
  };

  for (at, bolt_shows) in [(OUT_IN_THE_OPEN, true), (indoors, false)] {
    let mut weather = WeatherRun::new(&settled(WeatherKind::Storm, |_| ()), &at);
    let mut frames = 0;
    let mut thunder = None;

    while thunder.is_none() && frames < 1000 {
      weather.step(FRAME, &at, &daylight, EYE);
      thunder = weather.thunder();
      frames += 1;
    }

    // The first strike after the storm has raged its first wait, give or take a frame.
    assert!(
      (f64::from(frames) * FRAME - FIRST_WAIT).abs() < 2.0 * FRAME,
      "{frames}"
    );
    assert!(thunder.is_some_and(|delay| (0.4..=3.9).contains(&delay)));
    assert!(weather.now().flash > 0.9, "the flash is seen indoors too");

    let scene = weather.scene(
      &air_at(15.0, &weather),
      &camera,
      &meridian().manifest,
      SceneSmoke::NONE,
    );

    assert_eq!(scene.bolt.is_some(), bolt_shows, "{at:?}");
    weather.step(FRAME, &at, &daylight, EYE);
    assert_eq!(weather.thunder(), None, "one strike, told once");
  }
}

#[test]
fn a_rainbow_stands_as_rain_clears_under_a_low_sun_and_not_at_noon() {
  let camera = Camera::new(EYE[0], EYE[1], EYE[2], 0.0, 0.0);
  let bow_at = |hour: f64| {
    let mut weather = WeatherRun::new(
      &settled(WeatherKind::Rain, |options| {
        options.then = Some(WeatherKind::Clear);
      }),
      &OUT_IN_THE_OPEN,
    );

    weather.run_ahead(25.0, &OUT_IN_THE_OPEN, &Daylight::at(hour, 3.0), EYE);
    weather
      .scene(
        &air_at(hour, &weather),
        &camera,
        &meridian().manifest,
        SceneSmoke::NONE,
      )
      .bow
  };

  assert!(bow_at(17.0) > 0.1, "{}", bow_at(17.0));
  assert_eq!(bow_at(12.0).to_bits(), 0.0_f64.to_bits());
}

#[test]
fn no_weather_draws_nothing_but_keeps_its_clock_and_its_light() {
  let camera = Camera::new(EYE[0], EYE[1], EYE[2], 0.0, 0.0);
  let mut weather = WeatherRun::new(
    &settled(WeatherKind::Storm, |options| options.drawn = false),
    &OUT_IN_THE_OPEN,
  );

  weather.run_ahead(7.0, &OUT_IN_THE_OPEN, &Daylight::at(15.0, 3.0), EYE);

  let scene = weather.scene(
    &air_at(15.0, &weather),
    &camera,
    &meridian().manifest,
    SceneSmoke::NONE,
  );

  assert!(scene.falling.is_none() && scene.bolt.is_none());
  assert!(scene.clouds.edge >= 1.0 && scene.clouds.shadow_strength <= 0.0);
  assert_eq!(scene.wetness.to_bits(), 0.0_f64.to_bits());
  assert!((scene.seconds - 7.0).abs() < 1e-9);
  // The light is still the storm's.
  assert!(apart(&weather.now().conditions, &WeatherKind::Storm.conditions()) < 1e-4);
}
