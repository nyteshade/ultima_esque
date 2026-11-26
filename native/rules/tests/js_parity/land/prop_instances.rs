//! `rules::prop_instances` against `renderer/prop-instances.js`, over the made-up world.
//! Bit for bit: the rule has no transcendental in it.

use super::land_values::{chunk, named, numbers, record, rgb, without_terrain};
use crate::support::MadeUpWorld;
use fixture_support::Fixture;
use rules::prop_instances::{
  FROSTED, FULLY_SUNK, LEAF_CASTS, LEAF_SHADOW_FROM, NEEDLE_CASTS, PROP_SINK, SOLID_SHADOW_FROM,
  is_evergreen, leaf_tint, prop_instance, snow_terrain,
};
use world::{Manifest, PropRecord};

/// Cases in the `propInstance` group of `prop-instances.json`.
const PROP_INSTANCE_CASES: usize = 516;
/// Cases in the `leafTint` group: every turn a record can hold, three tints, both kinds.
const LEAF_TINT_CASES: usize = 1536;
/// Cases in the `isEvergreen` group.
const IS_EVERGREEN_CASES: usize = 15;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("prop-instances").group_names(),
    ["figures", "isEvergreen", "leafTint", "propInstance"]
  );
}

#[test]
fn prop_instance_stands_a_prop_in_the_same_place_in_the_same_colour() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();
  let fixture = Fixture::tracked("prop-instances");
  let chunk_tiles = fixture.extra("chunkTiles").count();
  let snowless = without_terrain(&world.manifest, "snow");

  fixture.check("propInstance", PROP_INSTANCE_CASES, |args| {
    let catalog = if args[1].boolean() {
      &world.manifest
    } else {
      &snowless
    };
    let manifest = Manifest {
      chunk_tiles,
      tile_size_meters: args[0].number(),
      ..catalog.clone()
    };
    let prop = prop_instance(
      &manifest,
      &sampler,
      snow_terrain(&manifest),
      chunk(&args[2]),
      chunk(&args[3]),
      &record(&args[4..9]),
      args[9].boolean(),
    );
    let [red, green, blue] = prop.tint;

    named(vec![
      ("x", prop.x.into()),
      ("y", prop.y.into()),
      ("z", prop.z.into()),
      ("turn", prop.turn.into()),
      ("scale", prop.scale.into()),
      ("red", red.into()),
      ("green", green.into()),
      ("blue", blue.into()),
    ])
  });
}

#[test]
fn leaf_tint_gives_every_tree_the_same_cast_of_leaf() {
  Fixture::tracked("prop-instances").check("leafTint", LEAF_TINT_CASES, |args| {
    let tree = PropRecord {
      model: 0,
      local_x: 0.0,
      local_z: 0.0,
      rotation: args[0].number(),
      scale: 1.0,
      tint: args[1].number(),
    };

    rgb(leaf_tint(&tree, args[2].boolean()))
  });
}

#[test]
fn is_evergreen_names_the_same_models() {
  Fixture::tracked("prop-instances").check("isEvergreen", IS_EVERGREEN_CASES, |args| {
    is_evergreen(args[0].text()).into()
  });
}

#[test]
fn the_figures_are_the_ones_javascript_names() {
  Fixture::tracked("prop-instances").check("figures", 1, |_| {
    named(vec![
      (
        "needleCasts",
        NEEDLE_CASTS.iter().map(|cast| numbers(cast)).collect(),
      ),
      (
        "leafCasts",
        LEAF_CASTS.iter().map(|cast| numbers(cast)).collect(),
      ),
      ("frosted", FROSTED.into()),
      ("propSink", PROP_SINK.into()),
      ("fullySunk", FULLY_SUNK.into()),
      ("solidShadowFrom", SOLID_SHADOW_FROM.into()),
      ("leafShadowFrom", LEAF_SHADOW_FROM.into()),
    ])
  });
}
