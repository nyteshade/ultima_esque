//! `rules` bystanders against `renderer/bystanders.js`, over the made-up world.
//!
//! The angler and the keeper stand where sine and cosine put them. One of the angler's
//! answers in this fixture shows the last place in which the platform's sine differs
//! from V8's (measured with Node 26.12 on macOS arm64), so the angler is compared within
//! the one tolerance of `Fixture::check_close`. Every answer of the keeper's has
//! JavaScript's bits and is held to them; if another platform's sine differs in the
//! last place there, the remedy is the same.

use super::support::{MadeUpWorld, bystander, landmark, or_null};
use fixture_support::{Fixture, JsValue};
use rules::{Bystanders, angler_of, farmhands_of, lightkeeper_of, miller_of, scarecrow_of};
use world::Manifest;

/// Cases in the `farmhandsOf` group of `bystanders.json`, as `npm run fixtures` reports
/// them.
const FARMHANDS_OF_CASES: usize = 412;
/// Cases in the `farmhandsWithoutFarmland` group.
const WITHOUT_FARMLAND_CASES: usize = 26;
/// Cases in the `scarecrowOf` group.
const SCARECROW_OF_CASES: usize = 360;
/// Cases in the `anglerOf` group.
const ANGLER_OF_CASES: usize = 638;
/// Cases in the `lightkeeperOf` group.
const LIGHTKEEPER_OF_CASES: usize = 924;
/// Cases in the `millerOf` group.
const MILLER_OF_CASES: usize = 864;
/// Cases in the `bystanders` group.
const BYSTANDERS_CASES: usize = 2102;

/// Landmarks the fixture's manifest lists for the `bystanders` group.
const LANDMARKS: usize = 12;

/// The kind of settlement the fixture asks `farmhandsWithoutFarmland` about.
const VILLAGE: &str = "village";

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("bystanders").group_names(),
    [
      "anglerOf",
      "bystanders",
      "farmhandsOf",
      "farmhandsWithoutFarmland",
      "lightkeeperOf",
      "millerOf",
      "scarecrowOf"
    ]
  );
}

#[test]
fn farmhands_of_sends_the_same_people_to_the_same_fields() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  Fixture::tracked("bystanders").check("farmhandsOf", FARMHANDS_OF_CASES, |args| {
    let village = landmark(&args[0], &args[1], &args[2]);

    farmhands_of(&world.manifest, &sampler, &village)
      .iter()
      .map(bystander)
      .collect()
  });
}

#[test]
fn farmhands_of_finds_nobody_where_the_catalog_has_no_farmland() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();
  let mut manifest = world.manifest.clone();

  for terrain in &mut manifest.terrains {
    if terrain.id == "farmland" {
      "fallow".clone_into(&mut terrain.id);
    }
  }

  Fixture::tracked("bystanders").check(
    "farmhandsWithoutFarmland",
    WITHOUT_FARMLAND_CASES,
    |args| {
      let village = landmark(&VILLAGE.into(), &args[0], &args[1]);

      farmhands_of(&manifest, &sampler, &village)
        .iter()
        .map(bystander)
        .collect()
    },
  );
}

#[test]
fn scarecrow_of_stands_it_in_the_same_field_facing_the_same_way() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  Fixture::tracked("bystanders").check("scarecrowOf", SCARECROW_OF_CASES, |args| {
    let village = landmark(&args[0], &args[1], &args[2]);

    or_null(
      scarecrow_of(&world.manifest, &sampler, &village).map(|scarecrow| {
        JsValue::object([
          ("x", scarecrow.x.into()),
          ("y", scarecrow.y.into()),
          ("turn", scarecrow.turn.into()),
        ])
      }),
    )
  });
}

#[test]
fn angler_of_stands_the_angler_at_the_same_place_on_the_pier() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  Fixture::tracked("bystanders").check_close("anglerOf", ANGLER_OF_CASES, |args| {
    let manifest = Manifest {
      tile_size_meters: args[0].number(),
      ..world.manifest.clone()
    };
    let port = landmark(&args[1], &args[2], &args[3]);

    or_null(
      angler_of(&manifest, &sampler, &port)
        .as_ref()
        .map(bystander),
    )
  });
}

#[test]
fn lightkeeper_of_stands_the_keeper_at_the_same_door() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  Fixture::tracked("bystanders").check("lightkeeperOf", LIGHTKEEPER_OF_CASES, |args| {
    let manifest = world.manifest_with(&args[0], &args[1]);
    let town = landmark(&args[2], &args[3], &args[4]);

    or_null(
      lightkeeper_of(&manifest, &sampler, &town)
        .as_ref()
        .map(bystander),
    )
  });
}

#[test]
fn miller_of_stands_the_miller_beside_the_same_mill() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  Fixture::tracked("bystanders").check("millerOf", MILLER_OF_CASES, |args| {
    let manifest = world.manifest_with(&args[0], &args[1]);
    let village = landmark(&args[2], &args[3], &args[4]);

    or_null(
      miller_of(&manifest, &sampler, &village)
        .as_ref()
        .map(bystander),
    )
  });
}

#[test]
fn bystanders_meets_the_same_person_at_the_same_distance_and_daylight() {
  let fixture = Fixture::tracked("bystanders");
  let world = MadeUpWorld::read();
  let manifest = Manifest {
    landmarks: fixture
      .extra("landmarks")
      .list()
      .iter()
      .map(|listed| landmark(listed.field("kind"), listed.field("x"), listed.field("y")))
      .collect(),
    ..world.manifest.clone()
  };
  let bystanders = Bystanders::new(&manifest, world.sampler());

  assert_eq!(manifest.landmarks.len(), LANDMARKS);

  fixture.check("bystanders", BYSTANDERS_CASES, |args| {
    bystanders
      .near(args[0].number(), args[1].number(), args[2].number())
      .as_ref()
      .map_or(JsValue::Undefined, bystander)
  });
}

#[test]
fn someone_standing_just_across_the_seam_is_met() {
  let fixture = Fixture::tracked("bystanders");
  let world = MadeUpWorld::read();
  let manifest = Manifest {
    landmarks: fixture
      .extra("landmarks")
      .list()
      .iter()
      .map(|listed| landmark(listed.field("kind"), listed.field("x"), listed.field("y")))
      .collect(),
    ..world.manifest.clone()
  };
  let sampler = world.sampler();
  let bystanders = Bystanders::new(&manifest, sampler);
  let (width, height) = (
    f64::from(manifest.width_tiles),
    f64::from(manifest.height_tiles),
  );
  let mut met = 0;

  for settlement in &manifest.landmarks {
    for person in farmhands_of(&manifest, &sampler, settlement) {
      let here = bystanders.near(person.x, person.y, 1.0).expect("someone");

      for (across, down) in [(1.0, 0.0), (0.0, 1.0), (-1.0, -1.0), (3.0, -2.0)] {
        let there = bystanders
          .near(person.x + across * width, person.y + down * height, 1.0)
          .expect("the same one, a whole map away");

        assert_eq!(there.key.to_bits(), here.key.to_bits());
        met += 1;
      }
    }
  }

  assert!(met >= 4, "only {met} meetings across a seam were tried");
}
