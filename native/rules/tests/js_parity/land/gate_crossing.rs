//! `rules::gate_crossing` against `renderer/gate-crossing.js`, over the made-up world.
//!
//! Where a traveller is set down comes of `Math.sin` and `Math.cos`, and some answers
//! show the last place in which the platform's differ from V8's, so `arrivalSpot` is
//! compared within the one tolerance of `Fixture::check_close`. The ground and the
//! crossings have no transcendental in them and are bit for bit.

use super::land_values::{named, position};
use crate::support::MadeUpWorld;
use fixture_support::{Fixture, JsValue};
use rules::gate_crossing::{
  ARRIVE_AWAY, ARRIVE_RINGS, ARRIVE_STEP, ARRIVE_WAYS, FADE_IN_SECONDS, FADE_OUT_SECONDS,
  GATE_RADIUS, GateApproach, GateCrossing, arrival_ground, arrival_spot,
};
use world::js_number::hypot;

/// Cases in the `arrivalGround` group of `gate-crossing.json`.
const ARRIVAL_GROUND_CASES: usize = 690;
/// Cases in the `arrivalSpot` group.
const ARRIVAL_SPOT_CASES: usize = 1800;
/// Crossings in the `crossing` group, and the frames in all of them.
const CROSSINGS: usize = 6;
/// See [`CROSSINGS`].
const FRAMES: usize = 572;

/// A stone out of a fixture, where -1 stands for none.
fn stone(value: &JsValue) -> Option<usize> {
  (value.number() >= 0.0).then(|| value.count() as usize)
}

/// A stone as the JavaScript holds it: its place, or -1 for none.
fn stone_or_minus_one(found: Option<usize>) -> JsValue {
  found.map_or(JsValue::Number(-1.0), position)
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("gate-crossing").group_names(),
    ["arrivalGround", "arrivalSpot", "crossing", "figures"]
  );
}

#[test]
fn arrival_ground_takes_the_same_ground_for_dry_and_open() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  Fixture::tracked("gate-crossing").check("arrivalGround", ARRIVAL_GROUND_CASES, |args| {
    let manifest = world.manifest_at_sea_level(&args[0]);

    arrival_ground(&manifest, &sampler, args[1].number(), args[2].number()).into()
  });
}

#[test]
fn arrival_spot_sets_a_traveller_down_on_the_same_spot() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();
  let fixture = Fixture::tracked("gate-crossing");
  let solids: Vec<Vec<(f64, f64, f64)>> = fixture
    .extra("solids")
    .list()
    .iter()
    .map(|round| {
      round
        .list()
        .iter()
        .map(|solid| {
          let figures = solid.list();

          (
            figures[0].number(),
            figures[1].number(),
            figures[2].number(),
          )
        })
        .collect()
    })
    .collect();

  fixture.check_close("arrivalSpot", ARRIVAL_SPOT_CASES, |args| {
    let round = &solids[args[1].count() as usize];
    let (x, y) = (args[2].number(), args[3].number());
    let standable = |px: f64, py: f64| {
      arrival_ground(&world.manifest, &sampler, px, py)
        && !round
          .iter()
          .any(|&(sx, sy, radius)| hypot(px - x - sx, py - y - sy) < radius)
    };

    arrival_spot(args[0].number(), (x, y), args[4].number(), standable).map_or(
      JsValue::Null,
      |spot| {
        named(vec![
          ("x", spot.x.into()),
          ("y", spot.y.into()),
          ("heading", spot.heading.into()),
        ])
      },
    )
  });
}

#[test]
fn a_crossing_fades_takes_and_holds_the_same_frame_by_frame() {
  let frames = std::cell::Cell::new(0);

  Fixture::tracked("gate-crossing").check("crossing", CROSSINGS, |args| {
    let mut crossing = GateCrossing::new();

    args[0]
      .list()
      .iter()
      .map(|frame| {
        let frame = frame.list();
        let step = crossing.update(
          frame[0].number(),
          &GateApproach {
            stone: stone(&frame[1]),
            meters: frame[2].number(),
            open: frame[3].number(),
            destination: stone(&frame[4]),
            afoot: frame[5].boolean(),
          },
        );

        frames.set(frames.get() + 1);

        named(vec![
          ("dark", step.dark.into()),
          ("arrive", stone_or_minus_one(step.arrive)),
          ("stage", crossing.stage.id().into()),
          ("bound", stone_or_minus_one(crossing.bound)),
          ("held", stone_or_minus_one(crossing.held)),
        ])
      })
      .collect()
  });

  assert_eq!(frames.get(), FRAMES);
}

#[test]
fn the_figures_are_the_ones_javascript_names() {
  Fixture::tracked("gate-crossing").check("figures", 1, |_| {
    named(vec![
      ("gateRadius", GATE_RADIUS.into()),
      ("arriveAway", ARRIVE_AWAY.into()),
      ("arriveWays", ARRIVE_WAYS.into()),
      ("arriveRings", ARRIVE_RINGS.into()),
      ("arriveStep", ARRIVE_STEP.into()),
      ("fadeOut", FADE_OUT_SECONDS.into()),
      ("fadeIn", FADE_IN_SECONDS.into()),
    ])
  });
}
