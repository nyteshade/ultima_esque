//! `rules::people` ships against `renderer/people/ship-courses.js`, over the made-up world
//! with its sea raised.
//!
//! A ship sails by the sine and cosine of its heading, floats in a swell of sines and
//! pitches and rolls by more, so the voyages are compared within the one tolerance of
//! `Fixture::check_close`.

use super::super::support::MadeUpWorld;
use fixture_support::{Fixture, JsValue};
use rules::people::{FLEET, STERN_LANTERN, Ship, ShipCourses};
use rules::water_surface::Sea;
use world::Manifest;

/// Scripted voyages in the `voyages` group of `ships.json`.
const VOYAGES: usize = 5;
/// Scripted runs in the `oddVoyages` group.
const ODD_RUNS: usize = 1;

/// Everything about a ship, in the order ships.cases.mjs records it.
fn listed(ship: &Ship) -> JsValue {
  // A ship's number is a small count, which a double holds exactly.
  let id = f64::from(u32::try_from(ship.id).unwrap());

  [
    id,
    ship.x,
    ship.y,
    ship.heading,
    ship.helm,
    ship.trail,
    ship.px,
    ship.py,
    ship.pz,
    ship.pitch,
    ship.roll,
  ]
  .into_iter()
  .map(JsValue::from)
  .collect()
}

/// Plays the frames of a fixture case over the made-up world, with the map's side and the
/// sea's height the case gives the manifest. After each frame, the points its wakes spread
/// from as `[x, z]` and, after each recorded one, every ship.
fn played(world: &MadeUpWorld, args: &[JsValue]) -> JsValue {
  let sampler = world.sampler();
  let manifest = Manifest {
    width_tiles: args[0].count(),
    height_tiles: args[0].count(),
    sea_level: args[1].number(),
    ..world.manifest.clone()
  };
  let record_every = usize::try_from(args[4].count()).unwrap();
  let mut courses = ShipCourses::new(&manifest, &sampler);
  // The sea's clock starts at 0 and runs on by each frame's length before the frame.
  let mut sea = Sea::of(&manifest, 0.0, args[2].number());

  args[3]
    .list()
    .iter()
    .enumerate()
    .map(|(at, frame)| {
      let frame = frame.list();

      sea.seconds += frame[0].number();

      let wakes: JsValue = courses
        .step(
          frame[0].number(),
          [frame[1].number(), frame[2].number()],
          frame[3].number(),
          &sea,
        )
        .into_iter()
        .map(|wake| wake.into_iter().map(JsValue::from).collect::<JsValue>())
        .collect();
      let ships = if at % record_every == 0 {
        courses.ships().iter().map(listed).collect()
      } else {
        JsValue::Null
      };

      [wakes, ships].into_iter().collect::<JsValue>()
    })
    .collect()
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("ships").group_names(),
    ["oddVoyages", "voyages"]
  );
}

#[test]
fn the_figures_are_the_javascript_ones() {
  let constants = Fixture::tracked("ships").extra("constants");
  let lantern: Vec<u64> = constants
    .field("STERN_LANTERN")
    .list()
    .iter()
    .map(|part| part.number().to_bits())
    .collect();

  assert_eq!(
    usize::try_from(constants.field("FLEET").count()).unwrap(),
    FLEET
  );
  assert_eq!(lantern, STERN_LANTERN.map(f64::to_bits));
}

#[test]
fn ships_appear_sail_turn_from_shoals_and_are_left_behind_the_same() {
  let world = MadeUpWorld::read();

  Fixture::tracked("ships").check_close("voyages", VOYAGES, |args| played(&world, args));
}

#[test]
fn ships_cope_with_frames_no_voyage_holds_the_same() {
  let world = MadeUpWorld::read();

  Fixture::tracked("ships").check_close("oddVoyages", ODD_RUNS, |args| played(&world, args));
}
