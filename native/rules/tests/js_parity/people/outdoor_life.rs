//! `rules::outdoor_life` against `renderer/outdoor-life-rule.js`.
//!
//! Everything here is plain arithmetic on its inputs and on seeded draws, so every group
//! is held bit for bit. The rain falls over the made-up world.

use super::super::support::MadeUpWorld;
use fixture_support::{Fixture, JsValue};
use rules::outdoor_life::{
  BAT_COUNTRY, BATS_OVERHEAD, FishRises, HEAD_ABOVE_FEET, MOUTH_ABOVE_FOCUS, RISE_RINGS, Rain,
  RainRings, WAKE_SIZE, bats_out, breath_effort, breath_shows, dust_dryness, fish_can_rise,
  insect_country, insects_calm, leaf_country, on_foot, rabbits_out, runner_speed,
};
use world::rng::Mulberry32;

/// Cases in each group of `outdoor-life.json`, as the generator reports them.
const RABBITS_OUT_CASES: usize = 240;
/// See [`RABBITS_OUT_CASES`].
const BATS_OUT_CASES: usize = 702;
/// See [`RABBITS_OUT_CASES`].
const INSECTS_CALM_CASES: usize = 76;
/// See [`RABBITS_OUT_CASES`].
const INSECT_COUNTRY_CASES: usize = 6;
/// See [`RABBITS_OUT_CASES`].
const LEAF_COUNTRY_CASES: usize = 12;
/// See [`RABBITS_OUT_CASES`].
const ON_FOOT_CASES: usize = 4;
/// See [`RABBITS_OUT_CASES`].
const BREATH_SHOWS_CASES: usize = 8;
/// See [`RABBITS_OUT_CASES`].
const BREATH_EFFORT_CASES: usize = 59;
/// See [`RABBITS_OUT_CASES`].
const RUNNER_SPEED_CASES: usize = 160;
/// See [`RABBITS_OUT_CASES`].
const DUST_DRYNESS_CASES: usize = 12;
/// See [`RABBITS_OUT_CASES`].
const FISH_CAN_RISE_CASES: usize = 108;
/// Scripted hours in the `fishRises` group.
const FISH_HOURS: usize = 4;
/// Scripted hours in the `rainRings` group.
const RAIN_HOURS: usize = 2;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("outdoor-life").group_names(),
    [
      "batsOut",
      "breathEffort",
      "breathShows",
      "dustDryness",
      "fishCanRise",
      "fishRises",
      "insectCountry",
      "insectsCalm",
      "leafCountry",
      "onFoot",
      "rabbitsOut",
      "rainRings",
      "runnerSpeed"
    ]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("outdoor-life").extra("constants");
  let country: Vec<&str> = constants
    .field("BAT_COUNTRY")
    .list()
    .iter()
    .map(JsValue::text)
    .collect();
  let rings: Vec<u64> = constants
    .field("RISE_RINGS")
    .list()
    .iter()
    .map(|size| size.number().to_bits())
    .collect();

  assert_eq!(country, BAT_COUNTRY);
  assert_eq!(rings, RISE_RINGS.map(f64::to_bits));

  for (name, value) in [
    ("BATS_OVERHEAD", BATS_OVERHEAD),
    ("MOUTH_ABOVE_FOCUS", MOUTH_ABOVE_FOCUS),
    ("HEAD_ABOVE_FEET", HEAD_ABOVE_FEET),
    ("WAKE_SIZE", WAKE_SIZE),
  ] {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}

#[test]
fn rabbits_are_as_willing_to_be_out() {
  Fixture::tracked("outdoor-life").check("rabbitsOut", RABBITS_OUT_CASES, |args| {
    rabbits_out(args[0].number(), args[1].number(), args[2].boolean()).into()
  });
}

#[test]
fn bats_are_as_much_out() {
  Fixture::tracked("outdoor-life").check("batsOut", BATS_OUT_CASES, |args| {
    bats_out(
      args[0].number(),
      args[1].number(),
      args[2].text(),
      args[3].boolean(),
      args[4].boolean(),
    )
    .into()
  });
}

#[test]
fn the_air_is_as_calm_for_insects() {
  Fixture::tracked("outdoor-life").check("insectsCalm", INSECTS_CALM_CASES, |args| {
    insects_calm(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn insects_and_leaves_are_asked_about_the_same_country() {
  let fixture = Fixture::tracked("outdoor-life");

  fixture.check("insectCountry", INSECT_COUNTRY_CASES, |args| {
    insect_country(args[0].text(), args[1].boolean()).into()
  });
  fixture.check("leafCountry", LEAF_COUNTRY_CASES, |args| {
    leaf_country(args[0].text(), args[1].boolean(), args[2].boolean()).into()
  });
}

#[test]
fn the_avatar_leaves_prints_and_shows_breath_in_the_same_states() {
  let fixture = Fixture::tracked("outdoor-life");

  fixture.check("onFoot", ON_FOOT_CASES, |args| {
    on_foot(args[0].boolean(), args[1].boolean()).into()
  });
  fixture.check("breathShows", BREATH_SHOWS_CASES, |args| {
    breath_shows(args[0].boolean(), args[1].boolean(), args[2].boolean()).into()
  });
  fixture.check("breathEffort", BREATH_EFFORT_CASES, |args| {
    breath_effort(args[0].number()).into()
  });
}

#[test]
fn a_runner_raises_dust_at_the_same_speed_on_ground_as_dry() {
  let fixture = Fixture::tracked("outdoor-life");

  fixture.check("runnerSpeed", RUNNER_SPEED_CASES, |args| {
    runner_speed(
      args[0].number(),
      args[1].number(),
      args[2].boolean(),
      args[3].boolean(),
    )
    .into()
  });
  fixture.check("dustDryness", DUST_DRYNESS_CASES, |args| {
    dust_dryness(args[0].number(), args[1].boolean()).into()
  });
}

#[test]
fn a_fish_can_rise_in_the_same_water() {
  Fixture::tracked("outdoor-life").check("fishCanRise", FISH_CAN_RISE_CASES, |args| {
    fish_can_rise(args[0].number(), args[1].number(), args[2].number()).into()
  });
}

#[test]
fn fish_rise_at_the_same_moments_in_the_same_places() {
  Fixture::tracked("outdoor-life").check("fishRises", FISH_HOURS, |args| {
    let mut generator = Mulberry32::new(args[0].count());
    let mut random = || generator.next_f64();
    let mut fish = FishRises::new();

    args[1]
      .list()
      .iter()
      .map(|frame| {
        let frame = frame.list();
        let avatar = [frame[1].number(), frame[2].number()];

        fish
          .step(
            frame[0].number(),
            avatar,
            frame[3].number(),
            frame[4].number(),
            &mut random,
          )
          .map_or(JsValue::Null, |place| {
            place.into_iter().map(JsValue::from).collect()
          })
      })
      .collect()
  });
}

#[test]
fn rain_pocks_the_same_water_with_the_same_rings() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();
  let tile = world.manifest.tile_size_meters;
  let ground_at = |x: f64, z: f64| sampler.height_at(x / tile, z / tile) * tile;

  Fixture::tracked("outdoor-life").check("rainRings", RAIN_HOURS, |args| {
    let mut generator = Mulberry32::new(args[0].count());
    let mut random = || generator.next_f64();
    let mut rain = RainRings::new();

    args[1]
      .list()
      .iter()
      .map(|frame| {
        let frame = frame.list();
        let falling = Rain {
          avatar: [frame[1].number(), frame[2].number()],
          fall: frame[3].number(),
          freezing: frame[4].boolean(),
          sea: world.manifest.sea_level * tile,
        };

        rain
          .step(frame[0].number(), &falling, ground_at, &mut random)
          .into_iter()
          .map(|ring| {
            [ring.x, ring.z, ring.size]
              .into_iter()
              .map(JsValue::from)
              .collect()
          })
          .collect::<JsValue>()
      })
      .collect()
  });
}
