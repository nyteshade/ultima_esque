//! `rules::place_rule` against `renderer/place-rule.js`. Bit for bit: distances are
//! `Math.hypot`, which `world::js_number::hypot` follows step for step.

use super::land_values::{named, position_or_null as index};
use crate::support::{blank_manifest, landmark};
use fixture_support::{Fixture, JsValue};
use rules::place_rule::{
  DoorLeads, DoorReach, Trail, door_at, doorway_of, path_of, person_at, place_use, talk_key,
};
use world::{Landmark, Manifest};

/// Cases in the `doorwayOf` group of `place-rule.json`.
const DOORWAY_OF_CASES: usize = 769;
/// Cases in the `doorAt` and `personAt` groups.
const ROOM_CASES: usize = 1612;
/// Cases in the `noRoom` group.
const NO_ROOM_CASES: usize = 40;
/// Cases in the `talkKey` group.
const TALK_KEY_CASES: usize = 120;
/// Cases in the `useOf` group: every combination of what can be at hand.
const USE_OF_CASES: usize = 48;
/// Cases in the `pathOf` group.
const PATH_OF_CASES: usize = 6;
/// Cases in the `trail` group.
const TRAIL_CASES: usize = 5;

/// Which of the fixture's made-up places has people, for the `noRoom` group.
const PEOPLED: usize = 1;

/// The doors of each of the fixture's made-up places.
fn doors(fixture: &Fixture) -> Vec<Vec<DoorReach>> {
  fixture
    .extra("doors")
    .list()
    .iter()
    .map(|room| {
      room
        .list()
        .iter()
        .map(|door| DoorReach {
          x: door.field("x").number(),
          z: door.field("z").number(),
          r: door.field("r").number(),
        })
        .collect()
    })
    .collect()
}

/// Where the people of each of the fixture's made-up places are.
fn people(fixture: &Fixture) -> Vec<Vec<(f64, f64)>> {
  fixture
    .extra("people")
    .list()
    .iter()
    .map(|room| {
      room
        .list()
        .iter()
        .map(|person| (person.field("x").number(), person.field("z").number()))
        .collect()
    })
    .collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("place-rule").group_names(),
    [
      "doorAt",
      "doorwayOf",
      "noRoom",
      "pathOf",
      "personAt",
      "talkKey",
      "trail",
      "useOf"
    ]
  );
}

#[test]
fn doorway_of_finds_the_same_entrance() {
  let fixture = Fixture::tracked("place-rule");
  let listed = fixture.extra("landmarks");
  let enterable: Vec<bool> = listed
    .list()
    .iter()
    .map(|entry| entry.field("enterable").boolean())
    .collect();
  let landmarks: Vec<Landmark> = listed
    .list()
    .iter()
    .map(|entry| Landmark {
      collision_radius_tiles: entry.field("collisionRadiusTiles").number(),
      ..landmark(&"".into(), entry.field("x"), entry.field("y"))
    })
    .collect();
  let manifest = Manifest {
    width_tiles: fixture.extra("tiles").count(),
    height_tiles: fixture.extra("tiles").count(),
    landmarks,
    ..blank_manifest()
  };
  let place_of = |found: &Landmark| {
    manifest
      .landmarks
      .iter()
      .position(|listed| std::ptr::eq(listed, found))
  };

  fixture.check("doorwayOf", DOORWAY_OF_CASES, |args| {
    let found = doorway_of(
      &manifest,
      |candidate| place_of(candidate).is_some_and(|at| enterable[at]),
      args[0].number(),
      args[1].number(),
      args[2].boolean(),
    );

    index(found.and_then(place_of))
  });
}

#[test]
fn door_at_finds_the_same_door() {
  let fixture = Fixture::tracked("place-rule");
  let doors = doors(&fixture);

  fixture.check("doorAt", ROOM_CASES, |args| {
    let room = args[0].count() as usize;

    index(door_at(&doors[room], args[1].number(), args[2].number()))
  });
}

#[test]
fn person_at_finds_the_same_person_unless_a_door_is_nearer() {
  let fixture = Fixture::tracked("place-rule");
  let doors = doors(&fixture);
  let people = people(&fixture);

  fixture.check("personAt", ROOM_CASES, |args| {
    let room = args[0].count() as usize;

    index(person_at(
      &people[room],
      &doors[room],
      args[1].number(),
      args[2].number(),
    ))
  });
}

#[test]
fn nothing_is_at_hand_out_in_the_world_and_people_are_met_where_there_are_no_doors() {
  let fixture = Fixture::tracked("place-rule");
  let people = people(&fixture);

  fixture.check("noRoom", NO_ROOM_CASES, |args| {
    let (x, z) = (args[0].number(), args[1].number());

    [
      index(door_at(&[], x, z)),
      index(person_at(&[], &[], x, z)),
      index(person_at(&people[PEOPLED], &[], x, z)),
    ]
    .into_iter()
    .collect()
  });
}

#[test]
fn talk_key_picks_a_persons_words_by_the_same_number() {
  Fixture::tracked("place-rule").check("talkKey", TALK_KEY_CASES, |args| {
    talk_key(args[0].number(), args[1].number()).into()
  });
}

#[test]
fn place_use_does_the_same_with_whatever_is_at_hand() {
  Fixture::tracked("place-rule").check("useOf", USE_OF_CASES, |args| {
    let door = match args[1].count() {
      0 => None,
      1 => Some(DoorLeads::Out),
      _ => Some(DoorLeads::In),
    };

    place_use(
      args[0].boolean(),
      door,
      args[2].boolean(),
      args[3].boolean(),
      args[4].boolean(),
    )
    .id()
    .into()
  });
}

#[test]
fn path_of_names_the_way_here_the_same() {
  Fixture::tracked("place-rule").check("pathOf", PATH_OF_CASES, |args| {
    let titles: Vec<&str> = args[0].list().iter().map(JsValue::text).collect();
    let title = (!args[1].is_missing()).then(|| args[1].text());

    path_of(&titles, title).as_str().into()
  });
}

#[test]
fn a_trail_leads_back_out_through_the_same_places_to_the_same_doors() {
  Fixture::tracked("place-rule").check("trail", TRAIL_CASES, |args| {
    let mut trail: Trail<u32> = Trail::new();

    args[0]
      .list()
      .iter()
      .map(|step| {
        let back = if step.is_missing() {
          trail.leave().map_or(JsValue::Null, |back| {
            named(vec![
              ("place", back.place.into()),
              ("x", back.x.into()),
              ("z", back.z.into()),
            ])
          })
        } else {
          let from = step.list()[0].count();

          trail.enter(
            (from != 0).then_some(from),
            step.list()[1].number(),
            step.list()[2].number(),
          );

          JsValue::Null
        };

        named(vec![
          ("back", back),
          (
            "places",
            trail.places().copied().map(JsValue::from).collect(),
          ),
        ])
      })
      .collect()
  });
}
