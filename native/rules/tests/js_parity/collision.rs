//! `rules::collision` against `renderer/collision.js` and `renderer/prop-colliders.js`,
//! over the made-up walking world. Everything is compared bit for bit but the heights to
//! stand at: a floe's top follows the sea's surface through `Math.sin`, so those are
//! compared within the one tolerance.

use super::support::{sampler_of, walk_world};
use fixture_support::{Fixture, JsValue};
use rules::water_surface::Sea;
use rules::{Collision, PropColliders, SIDESTEPS};
use world::World;

/// Cases in each of the `blocked` and `groundAt` groups of `collision.json`, as
/// `npm run fixtures` reports them.
const PLACE_CASES: usize = 1626;
/// Cases in the `move` group.
const MOVE_CASES: usize = 2631;
/// Cases in the `inProp` group.
const IN_PROP_CASES: usize = 4028;

/// The moment of the sea the fixture's heights were asked at.
fn fixture_sea(world: &World) -> Sea {
  let sea = Fixture::tracked("collision").extra("sea");

  Sea::of(
    &world.manifest,
    sea.field("seconds").number(),
    sea.field("tide").number(),
  )
}

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("collision").group_names(),
    ["blocked", "footingAt", "groundAt", "inProp", "move"]
  );
}

#[test]
fn the_sidesteps_are_the_cosines_and_sines_javascript_computes() {
  let turns = Fixture::tracked("collision").extra("sidesteps");
  let javascript: Vec<Vec<u64>> = turns
    .list()
    .iter()
    .map(|pair| {
      pair
        .list()
        .iter()
        .map(|part| part.number().to_bits())
        .collect()
    })
    .collect();
  let rust: Vec<Vec<u64>> = SIDESTEPS
    .iter()
    .map(|pair| pair.iter().map(|part| part.to_bits()).collect())
    .collect();

  assert_eq!(rust, javascript);
}

#[test]
fn blocked_shuts_the_same_ground_places_hedges_and_trunks() {
  let world = walk_world();
  let sampler = sampler_of(&world);
  let collision = Collision::new(&world, &sampler).unwrap();

  Fixture::tracked("collision").check("blocked", PLACE_CASES, |args| {
    collision
      .blocked(&sampler, args[0].number(), args[1].number())
      .into()
  });
}

#[test]
fn ground_at_stands_on_the_same_terrain_ice_and_bridge_decks() {
  let world = walk_world();
  let sampler = sampler_of(&world);
  let collision = Collision::new(&world, &sampler).unwrap();
  let sea = fixture_sea(&world);

  Fixture::tracked("collision").check_close("groundAt", PLACE_CASES, |args| {
    collision
      .ground_at(&sampler, &sea, args[0].number(), args[1].number())
      .into()
  });
}

#[test]
fn footing_at_names_the_same_ground_floes_and_decks_underfoot() {
  let world = walk_world();
  let sampler = sampler_of(&world);
  let collision = Collision::new(&world, &sampler).unwrap();
  let sea = fixture_sea(&world);

  Fixture::tracked("collision").check_close("footingAt", PLACE_CASES, |args| {
    let footing = collision.footing_at(&sampler, &sea, args[0].number(), args[1].number());

    JsValue::object([
      ("height", footing.height.into()),
      ("surface", footing.surface.id().into()),
    ])
  });
}

#[test]
fn an_endless_reach_is_within_reach_of_every_prop_and_comes_back() {
  let world = walk_world();
  let props = PropColliders::new(&world).unwrap();
  let mut bare = world.clone();

  bare.manifest.models.clear();

  let none = PropColliders::new(&bare).unwrap();

  for reach in [f64::INFINITY, 1e12, 1e300] {
    assert!(props.within(3.3, 4.4, reach), "a reach of {reach}");
    assert!(props.within(-70.5, 1e6, reach), "a reach of {reach}");
    assert!(!none.within(3.3, 4.4, reach), "a reach of {reach}");
  }

  assert!(!props.within(3.3, 4.4, f64::NEG_INFINITY));
  assert!(!props.within(3.3, 4.4, f64::NAN));
  assert!(!props.within(f64::NAN, 4.4, f64::INFINITY));
}

#[test]
fn step_takes_turns_aside_and_refuses_the_same_steps() {
  let world = walk_world();
  let sampler = sampler_of(&world);
  let collision = Collision::new(&world, &sampler).unwrap();

  Fixture::tracked("collision").check("move", MOVE_CASES, |args| {
    let to = collision.step(
      &sampler,
      args[0].number(),
      args[1].number(),
      args[2].number(),
      args[3].number(),
    );

    JsValue::object([("x", to.x.into()), ("y", to.y.into())])
  });
}

#[test]
fn prop_colliders_find_the_same_trunks_and_boulders_within_reach() {
  let props = PropColliders::new(&walk_world()).unwrap();

  Fixture::tracked("collision").check("inProp", IN_PROP_CASES, |args| {
    props
      .within(args[0].number(), args[1].number(), args[2].number())
      .into()
  });
}
