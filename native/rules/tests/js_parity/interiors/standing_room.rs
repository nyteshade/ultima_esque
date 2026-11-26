//! `rules::interiors::StandingRoom` against `renderer/interiors/standing-room.js`:
//! where the avatar may stand in every planned place, where it appears, and the refusal
//! of a plan that puts something solid there. Bit for bit.

use super::plan_support::plan_of;
use super::support::{kept, spot};
use fixture_support::{Fixture, JsValue};
use rules::interiors::furnishing::furniture::crate_of;
use rules::interiors::{RoomPlan, StandingRoom};

/// Places in the `standingRoom` group of `standing-room.json`.
const PLACES: usize = 94;
/// Cases in the `refusals` group.
const REFUSALS: usize = 28;

/// Half the side of the crate the made-up places hold, in meters. Same value as `HALF`
/// in `standing-room.cases.mjs`.
const CRATE_SIDE: f64 = 0.8;

/// Tries the avatar at the grid of places `tried` in `standing-room.cases.mjs` tries.
fn tried(plan: &RoomPlan, room: &StandingRoom, samples: u32, beyond: f64) -> String {
  let colliders = plan.colliders();
  let along = |index: u32, size: f64| {
    (f64::from(index) / f64::from(samples - 1) * 2.0 - 1.0) * (size / 2.0 + beyond)
  };

  (0..samples)
    .flat_map(|j| (0..samples).map(move |i| (i, j)))
    .map(|(i, j)| {
      if room.blocked(&colliders, along(i, plan.w), along(j, plan.d)) {
        '#'
      } else {
        '.'
      }
    })
    .collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("standing-room").group_names(),
    ["refusals", "standingRoom"]
  );
}

#[test]
fn the_avatar_may_stand_in_the_same_places_and_appears_at_the_same_one() {
  let fixture = Fixture::tracked("standing-room");
  let samples = fixture.extra("samples").count();
  let beyond = fixture.extra("beyond").number();

  fixture.check("standingRoom", PLACES, |args| {
    let plan = plan_of(args);
    let room = StandingRoom::of(&plan).unwrap();

    JsValue::object([
      ("spawn", spot(room.spawn)),
      (
        "tried",
        tried(&plan, &room, samples, beyond).as_str().into(),
      ),
    ])
  });
}

#[test]
fn a_plan_with_something_solid_at_the_entry_is_refused_in_the_same_words() {
  Fixture::tracked("standing-room").check("refusals", REFUSALS, |args| {
    let plan = RoomPlan {
      title: kept(&args[0]),
      outdoor: args[1].boolean(),
      w: args[2].number(),
      d: args[3].number(),
      h: 4.0,
      wall: "#888888",
      floor: "#777777",
      planks: false,
      bare: false,
      cold: false,
      livestock: false,
      items: vec![crate_of(
        args[4].number(),
        args[5].number(),
        Some(CRATE_SIDE),
      )],
    };

    match StandingRoom::of(&plan) {
      Ok(room) => spot(room.spawn),
      Err(refusal) => JsValue::object([
        ("throws", "RangeError".into()),
        ("message", refusal.to_string().as_str().into()),
      ]),
    }
  });
}
