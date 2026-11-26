//! `rules::chunk_place` against `renderer/chunk-place.js`, over the made-up world. Bit
//! for bit.

use super::land_values::{chunk, cut, place};
use crate::support::MadeUpWorld;
use fixture_support::Fixture;
use rules::chunk_place::{chunk_place, in_chunk, standing_place};

/// Cases in each group of `chunk-place.json`, as `npm run fixtures` reports them.
const CASES: usize = 1485;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("chunk-place").group_names(),
    ["chunkPlace", "inChunk", "standingPlace"]
  );
}

#[test]
fn chunk_place_puts_a_place_the_same_distance_from_the_chunks_corner() {
  let world = MadeUpWorld::read();

  Fixture::tracked("chunk-place").check("chunkPlace", CASES, |args| {
    let manifest = cut(&world.manifest, &args[0], &args[1]);

    place(chunk_place(
      &manifest,
      chunk(&args[2]),
      chunk(&args[3]),
      args[4].number(),
      args[5].number(),
      args[6].number(),
    ))
  });
}

#[test]
fn standing_place_stands_a_thing_on_the_same_ground() {
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  Fixture::tracked("chunk-place").check("standingPlace", CASES, |args| {
    let manifest = cut(&world.manifest, &args[0], &args[1]);

    place(standing_place(
      &manifest,
      &sampler,
      chunk(&args[2]),
      chunk(&args[3]),
      args[4].number(),
      args[5].number(),
    ))
  });
}

#[test]
fn in_chunk_puts_a_place_in_the_same_chunk() {
  let world = MadeUpWorld::read();

  Fixture::tracked("chunk-place").check("inChunk", CASES, |args| {
    let manifest = cut(&world.manifest, &args[0], &args[1]);

    in_chunk(
      &manifest,
      chunk(&args[2]),
      chunk(&args[3]),
      args[4].number(),
      args[5].number(),
    )
    .into()
  });
}
