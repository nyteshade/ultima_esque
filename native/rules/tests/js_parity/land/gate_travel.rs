//! `rules::gate_crossing::GateTravel`, `rules::waystone_gates::gate_lights` and
//! `GateSky::at` against `renderer/gate-travel.js`, `renderer/gate-light.js` and `gateSky`
//! in `renderer/waystone-gates.js`: seventeen made-up waystones on the made-up walking
//! world, with its real collision saying where a traveller can be set down.
//!
//! Where a traveller is set down, the sun's and the moon's heights and the waver of a
//! gate's light come of `Math.sin` and `Math.cos`, so all three are compared within the
//! one tolerance of `Fixture::check_close`. Text, stages and stones are always exact.

use std::cell::RefCell;

use super::land_values::{named, numbers, position, rgb};
use crate::support::{sampler_of, walk_world};
use fixture_support::{Fixture, JsValue};
use rules::Collision;
use rules::daylight::LUNAR_DAYS;
use rules::gate_crossing::{GateTravel, GateTraveller, GateWorld};
use rules::waystone_gates::{
  GATE_HEIGHT, GATE_LIFT, GATE_MONTH, GATE_SEEN_FROM, GATE_WIDTH, GateSky, LAMP_DECAY, LAMP_FULL,
  LAMP_REACH, WAVER, WAVER_RATE, gate_lights, gate_rings,
};
use world::{Facing, Landmark, World};

/// The sessions of `gate-travel.json` and the frames in each, as `npm run fixtures`
/// reports them.
const SESSIONS: [(&str, usize); 7] = [
  (
    "travel: into an open gate by night, out at the far stone, on and back into that one",
    370,
  ),
  (
    "travel: through a gate by day, which is shut and says when it opens",
    140,
  ),
  (
    "travel: at dusk, the gate only part open and taking nobody yet",
    110,
  ),
  (
    "travel: flying and then swimming through an open gate, which takes only those on foot",
    145,
  ),
  (
    "travel: into a gate that leads to a stone out at sea, with nowhere to be set down",
    140,
  ),
  (
    "travel: to the stone left over from the rings, where no gate stands",
    120,
  ),
  (
    "travel: frames of lengths no clock should give in the middle of a crossing",
    141,
  ),
];
/// Cases in the `gateSky` group.
const GATE_SKY_CASES: usize = 256;
/// Cases in the `gateLights` group.
const GATE_LIGHTS_CASES: usize = 288;

/// The made-up walking world with the fixture's waystones for its landmarks, each
/// standing at the height of the ground under it.
fn world_of_stones(fixture: &Fixture) -> World {
  let mut world = walk_world();
  let heights: Vec<f64> = {
    let sampler = sampler_of(&world);

    fixture
      .extra("stones")
      .list()
      .iter()
      .map(|stone| sampler.height_at(stone.list()[0].number(), stone.list()[1].number()))
      .collect()
  };

  world.manifest.landmarks = fixture
    .extra("stones")
    .list()
    .iter()
    .zip(heights)
    .enumerate()
    .map(|(index, (stone, height))| Landmark {
      kind: String::new(),
      model: "waystone".to_owned(),
      name: format!("Waystone {}", index + 1),
      x: stone.list()[0].number(),
      y: stone.list()[1].number(),
      rotation: 0.0,
      facing: Facing::South,
      height,
      width_tiles: 0.0,
      depth_tiles: 0.0,
      footprint_tiles: 0.0,
      rise_tiles: 0.0,
      gate: None,
      collision_radius_tiles: 0.0,
      visible_from_tiles: 0.0,
      tiles: 1,
    })
    .collect();

  world
}

/// A stone as the JavaScript holds it: its place, or -1 for none.
fn stone_or_minus_one(found: Option<usize>) -> JsValue {
  found.map_or(JsValue::Number(-1.0), position)
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  let mut expected: Vec<&str> = SESSIONS.iter().map(|(name, _)| *name).collect();

  expected.extend(["figures", "gateLights", "gateSky"]);
  expected.sort_unstable();
  assert_eq!(Fixture::tracked("gate-travel").group_names(), expected);
}

#[test]
fn the_figures_of_a_gates_light_are_the_javascript_ones() {
  Fixture::tracked("gate-travel").check("figures", 1, |_| {
    named(vec![
      ("gateWidth", GATE_WIDTH.into()),
      ("gateHeight", GATE_HEIGHT.into()),
      ("gateLift", GATE_LIFT.into()),
      ("gateSeenFrom", GATE_SEEN_FROM.into()),
      ("lampFull", LAMP_FULL.into()),
      ("lampReach", LAMP_REACH.into()),
      ("lampDecay", LAMP_DECAY.into()),
      ("waverRate", WAVER_RATE.into()),
      ("waver", WAVER.into()),
    ])
  });
}

#[test]
fn a_ring_has_a_stone_for_each_day_of_the_moons_month() {
  assert_eq!(f64::from(GATE_MONTH).to_bits(), LUNAR_DAYS.to_bits());
  assert_eq!(
    Fixture::tracked("gate-travel").extra("month").count(),
    GATE_MONTH
  );
}

#[test]
fn the_sky_the_gates_go_by_is_the_daylights_at_that_hour_and_day() {
  Fixture::tracked("gate-travel").check_close("gateSky", GATE_SKY_CASES, |args| {
    let sky = GateSky::at(args[0].number(), args[1].number());

    numbers(&[sky.sun_height, sky.moon_height, sky.moon_phase])
  });
}

#[test]
fn the_gates_seen_their_light_and_the_lamp_are_the_same() {
  let fixture = Fixture::tracked("gate-travel");
  let world = world_of_stones(&fixture);
  let rings = gate_rings(&world.manifest.landmarks, GATE_MONTH);

  fixture.check_close("gateLights", GATE_LIGHTS_CASES, |args| {
    let mut manifest = world.manifest.clone();

    manifest.tile_size_meters = args[0].number();

    let sky = GateSky::at(args[1].number(), args[2].number());
    let lights = gate_lights(
      &manifest,
      &rings,
      args[3].number(),
      args[4].number(),
      &sky,
      args[5].number(),
    );

    named(vec![
      (
        "gates",
        lights
          .gates
          .iter()
          .map(|gate| {
            named(vec![
              ("stone", position(gate.stone)),
              ("position", numbers(&gate.position)),
              ("meters", gate.meters.into()),
              ("light", gate.light.into()),
              ("color", rgb(gate.color)),
              ("glow", rgb(gate.glow)),
            ])
          })
          .collect(),
      ),
      (
        "lamp",
        lights.lamp.map_or(JsValue::Null, |lamp| {
          named(vec![
            ("stone", position(lamp.stone)),
            ("position", numbers(&lamp.position)),
            ("color", rgb(lamp.color)),
            ("intensity", lamp.intensity.into()),
          ])
        }),
      ),
    ])
  });
}

#[test]
fn a_traveller_is_taken_set_down_and_told_the_same_frame_by_frame() {
  let fixture = Fixture::tracked("gate-travel");
  let world = world_of_stones(&fixture);
  let sampler = sampler_of(&world);
  // What stands on the ground is the walking world's own: the stones add nothing solid.
  let collision = Collision::new(&walk_world(), &sampler).unwrap();
  let rings = gate_rings(&world.manifest.landmarks, GATE_MONTH);
  let gates = GateWorld {
    manifest: &world.manifest,
    sampler: &sampler,
    rings: &rings,
  };
  let mut arrivals = 0;

  for (session, frames) in SESSIONS {
    let travel = RefCell::new(GateTravel::new());
    let arrived = RefCell::new(0);

    fixture.check_close(session, frames, |args| {
      let mut travel = travel.borrow_mut();
      let step = travel.update(
        &gates,
        args[0].number(),
        &GateTraveller {
          x: args[1].number(),
          y: args[2].number(),
          heading: args[3].number(),
          flying: args[4].boolean(),
          swimming: args[5].boolean(),
        },
        &GateSky {
          sun_height: args[6].number(),
          moon_height: args[7].number(),
          moon_phase: args[8].number(),
        },
        args[9].number(),
        |x, y| collision.blocked(&sampler, x, y),
      );

      *arrived.borrow_mut() += usize::from(step.arrival.is_some());

      named(vec![
        ("dark", step.dark.into()),
        (
          "arrival",
          step.arrival.map_or(JsValue::Null, |spot| {
            named(vec![
              ("x", spot.x.into()),
              ("y", spot.y.into()),
              ("heading", spot.heading.into()),
            ])
          }),
        ),
        ("notice", step.notice.as_str().into()),
        (
          "stone",
          stone_or_minus_one(step.near.map(|near| near.stone)),
        ),
        (
          "meters",
          step.near.map_or(f64::INFINITY, |near| near.meters).into(),
        ),
        ("stage", travel.crossing.stage.id().into()),
        ("bound", stone_or_minus_one(travel.crossing.bound)),
        ("held", stone_or_minus_one(travel.crossing.held)),
      ])
    });
    arrivals += arrived.into_inner();
  }

  // Twice in the first session and once in the last: nobody else is taken.
  assert_eq!(arrivals, 3);
}
