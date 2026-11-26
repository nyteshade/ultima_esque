//! `rules::waystone_gates` against `renderer/waystone-gates.js`.
//!
//! A gate's colour is `Math.cos` of the moon's phase, and some answers of `gateState` show
//! the last place in which the platform's cosine differs from V8's (measured with Node
//! 26.12 on macOS arm64), so it is compared within the one tolerance of
//! `Fixture::check_close`. Every answer of `gateGlow` has JavaScript's bits and is held to
//! them; if another platform's cosine differs there, the remedy is the same. Everything
//! else has no transcendental in it and is bit for bit.

use super::land_values::{named, numbers, position, rgb};
use crate::support::{blank_manifest, landmark};
use fixture_support::{Fixture, JsValue};
use rules::waystone_gates::{
  GATE_NOTICED_WITHIN, GLOW_FULL_MOON, GLOW_NEW_MOON, GateRings, GateSky, MOON_UP_FROM,
  MOON_UP_FULL, MOONRISE_HOUR, MOONSET_HOUR, NearestGate, SUN_DOWN_FROM, SUN_DOWN_FULL,
  gate_destination, gate_glow, gate_notice, gate_openness, gate_rings, gate_state, lunar_night,
  nearest_gate,
};
use world::{Landmark, Manifest};

/// Cases in the `gateRings` group of `waystone-gates.json`.
const GATE_RINGS_CASES: usize = 42;
/// Cases in the `lunarNight` group.
const LUNAR_NIGHT_CASES: usize = 168;
/// Cases in the `gateOpenness` group.
const GATE_OPENNESS_CASES: usize = 545;
/// Cases in the `gateDestination` group.
const GATE_DESTINATION_CASES: usize = 1045;
/// Cases in the `gateGlow` group.
const GATE_GLOW_CASES: usize = 28;
/// Cases in the `gateState` group.
const GATE_STATE_CASES: usize = 728;
/// Cases in the `nearestGate` group.
const NEAREST_GATE_CASES: usize = 273;
/// Cases in the `gateNotice` group.
const GATE_NOTICE_CASES: usize = 1827;

/// Days in the month the fixture rings its worlds by for every group but `gateRings`.
const MONTH: u32 = 8;

/// The lists of landmarks the fixture tries the gates on.
fn worlds(fixture: &Fixture) -> Vec<Vec<Landmark>> {
  fixture
    .extra("worlds")
    .list()
    .iter()
    .map(|listed| {
      listed
        .list()
        .iter()
        .map(|entry| Landmark {
          model: entry.field("model").text().to_owned(),
          name: entry.field("name").text().to_owned(),
          ..landmark(&"".into(), entry.field("x"), entry.field("y"))
        })
        .collect()
    })
    .collect()
}

/// Each of the fixture's worlds, ringed by a month of eight days.
fn ringed(fixture: &Fixture) -> Vec<GateRings> {
  worlds(fixture)
    .iter()
    .map(|landmarks| gate_rings(landmarks, MONTH))
    .collect()
}

/// A count, or -1 where the rule has none.
fn count_or_minus_one(found: Option<u32>) -> JsValue {
  found.map_or(JsValue::Number(-1.0), JsValue::from)
}

/// A place in a list, or -1 where the rule found none.
fn position_or_minus_one(found: Option<usize>) -> JsValue {
  found.map_or(JsValue::Number(-1.0), position)
}

/// A night out of a fixture, where -1 stands for none.
fn night(value: &JsValue) -> Option<u32> {
  (value.number() >= 0.0).then(|| value.count())
}

/// The sky out of three values of a fixture case.
fn sky(values: &[JsValue]) -> GateSky {
  GateSky {
    sun_height: values[0].number(),
    moon_height: values[1].number(),
    moon_phase: values[2].number(),
  }
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("waystone-gates").group_names(),
    [
      "figures",
      "gateDestination",
      "gateGlow",
      "gateNotice",
      "gateOpenness",
      "gateRings",
      "gateState",
      "lunarNight",
      "nearestGate"
    ]
  );
}

#[test]
fn gate_rings_joins_the_same_stones_in_the_same_rings() {
  let fixture = Fixture::tracked("waystone-gates");
  let worlds = worlds(&fixture);

  fixture.check("gateRings", GATE_RINGS_CASES, |args| {
    let rings = gate_rings(&worlds[args[0].count() as usize], args[1].count());

    named(vec![
      ("ringSize", rings.ring_size.into()),
      ("ringCount", rings.ring_count.into()),
      (
        "stones",
        rings
          .stones
          .iter()
          .map(|stone| {
            named(vec![
              ("landmark", position(stone.landmark)),
              ("name", stone.name.as_str().into()),
              ("x", stone.x.into()),
              ("y", stone.y.into()),
              ("ring", count_or_minus_one(stone.ring)),
              ("place", count_or_minus_one(stone.place)),
            ])
          })
          .collect(),
      ),
    ])
  });
}

#[test]
fn lunar_night_names_the_same_night_of_the_month() {
  Fixture::tracked("waystone-gates").check("lunarNight", LUNAR_NIGHT_CASES, |args| {
    count_or_minus_one(lunar_night(args[0].number(), args[1].count()))
  });
}

#[test]
fn gate_openness_opens_the_gates_as_far_under_the_same_sky() {
  Fixture::tracked("waystone-gates").check("gateOpenness", GATE_OPENNESS_CASES, |args| {
    gate_openness(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn gate_destination_leads_every_gate_to_the_same_stone() {
  let fixture = Fixture::tracked("waystone-gates");
  let rings = ringed(&fixture);

  fixture.check("gateDestination", GATE_DESTINATION_CASES, |args| {
    position_or_minus_one(gate_destination(
      &rings[args[0].count() as usize],
      args[1].count() as usize,
      night(&args[2]),
    ))
  });
}

#[test]
fn gate_glow_follows_the_moon_to_the_same_colour() {
  Fixture::tracked("waystone-gates").check("gateGlow", GATE_GLOW_CASES, |args| {
    rgb(gate_glow(args[0].number()))
  });
}

#[test]
fn gate_state_gives_the_picture_the_same_gate() {
  let fixture = Fixture::tracked("waystone-gates");
  let rings = ringed(&fixture);

  fixture.check_close("gateState", GATE_STATE_CASES, |args| {
    let gate = gate_state(
      &rings[args[0].count() as usize],
      args[1].count() as usize,
      &sky(&args[2..5]),
    );

    named(vec![
      ("open", gate.open.into()),
      ("destination", position_or_minus_one(gate.destination)),
      ("glow", rgb(gate.glow)),
    ])
  });
}

#[test]
fn nearest_gate_finds_the_same_stone_as_far_off() {
  let fixture = Fixture::tracked("waystone-gates");
  let rings = ringed(&fixture);
  let map = fixture.extra("map");
  let manifest = Manifest {
    width_tiles: map.field("widthTiles").count(),
    height_tiles: map.field("heightTiles").count(),
    tile_size_meters: map.field("tileSizeMeters").number(),
    ..blank_manifest()
  };

  fixture.check("nearestGate", NEAREST_GATE_CASES, |args| {
    let found = nearest_gate(
      &manifest,
      &rings[args[0].count() as usize],
      args[1].number(),
      args[2].number(),
    );

    named(vec![
      ("stone", position_or_minus_one(found.map(|near| near.stone))),
      (
        "meters",
        found.map_or(f64::INFINITY, |near| near.meters).into(),
      ),
    ])
  });
}

#[test]
fn gate_notice_says_the_same_of_the_gate_at_hand() {
  let fixture = Fixture::tracked("waystone-gates");
  let rings = ringed(&fixture);

  fixture.check("gateNotice", GATE_NOTICE_CASES, |args| {
    let near = (args[1].number() >= 0.0).then(|| NearestGate {
      stone: args[1].count() as usize,
      meters: args[2].number(),
    });

    gate_notice(
      &rings[args[0].count() as usize],
      near,
      &sky(&args[3..6]),
      args[6].number(),
    )
    .as_str()
    .into()
  });
}

#[test]
fn the_figures_are_the_ones_javascript_names() {
  Fixture::tracked("waystone-gates").check("figures", 1, |_| {
    named(vec![
      ("moonUp", numbers(&[MOON_UP_FROM, MOON_UP_FULL])),
      ("sunDown", numbers(&[SUN_DOWN_FROM, SUN_DOWN_FULL])),
      ("moonrise", MOONRISE_HOUR.into()),
      ("moonset", MOONSET_HOUR.into()),
      ("glowNewMoon", rgb(GLOW_NEW_MOON)),
      ("glowFullMoon", rgb(GLOW_FULL_MOON)),
      ("noticedWithin", GATE_NOTICED_WITHIN.into()),
    ])
  });
}
