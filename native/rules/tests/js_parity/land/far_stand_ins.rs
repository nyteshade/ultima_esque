//! `rules::far_stand_ins` against `renderer/far-stand-ins.js`, over the made-up world.
//!
//! A stand-in's colour is made linear by the sRGB curve, which goes through `Math.pow`.
//! Every answer in this fixture has JavaScript's bits all the same (measured with Node
//! 26.12 on macOS arm64) and is held to them; if another platform's `pow` differs in the
//! last place, compare `farStandIn` with `Fixture::check_close`.

use super::land_values::{chunk, hex, named, record};
use crate::support::MadeUpWorld;
use fixture_support::{Fixture, JsValue};
use rules::far_stand_ins::{STAND_INS, far_stand_in, stand_in_for};
use world::Manifest;

/// Cases in the `standInFor` group of `far-stand-ins.json`.
const STAND_IN_FOR_CASES: usize = 17;
/// Cases in the `farStandIn` group.
const FAR_STAND_IN_CASES: usize = 132;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("far-stand-ins").group_names(),
    ["farStandIn", "standInFor"]
  );
}

#[test]
fn stand_in_for_gives_each_model_the_same_stand_in() {
  Fixture::tracked("far-stand-ins").check("standInFor", STAND_IN_FOR_CASES, |args| {
    stand_in_for(args[0].text()).map_or(JsValue::Null, |kind| {
      named(vec![
        ("shape", kind.shape.id().into()),
        ("height", kind.height.into()),
        ("color", hex(kind.color)),
      ])
    })
  });
}

#[test]
fn far_stand_in_stands_it_in_the_trees_place_at_its_size_in_its_colour() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();
  let fixture = Fixture::tracked("far-stand-ins");
  let chunk_tiles = fixture.extra("chunkTiles").count();

  fixture.check("farStandIn", FAR_STAND_IN_CASES, |args| {
    let manifest = Manifest {
      chunk_tiles,
      tile_size_meters: args[0].number(),
      ..world.manifest.clone()
    };
    let kind = &STAND_INS[args[1].count() as usize];
    let tree = record(&[
      args[4].clone(),
      args[5].clone(),
      JsValue::Number(0.0),
      args[6].clone(),
      args[7].clone(),
    ]);
    let stand_in = far_stand_in(
      &manifest,
      &sampler,
      chunk(&args[2]),
      chunk(&args[3]),
      &tree,
      kind,
    );
    let [red, green, blue] = stand_in.color;

    named(vec![
      ("x", stand_in.x.into()),
      ("y", stand_in.y.into()),
      ("z", stand_in.z.into()),
      ("size", stand_in.size.into()),
      ("red", red.into()),
      ("green", green.into()),
      ("blue", blue.into()),
    ])
  });
}
