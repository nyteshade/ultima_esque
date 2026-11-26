//! The made-up world itself: the Rust tests must have rebuilt the same world the
//! JavaScript rules were run over, or no rule test below means anything.

use super::support::MadeUpWorld;
use fixture_support::Fixture;

/// Cases in each group of `rules-world.json`, as `npm run fixtures` reports them.
const PLACE_CASES: usize = 334;

/// The made-up world's side, in tiles, and its terrains: Meridian's twenty.
const SIDE_TILES: u32 = 24;
/// See [`SIDE_TILES`].
const TERRAINS: usize = 20;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("rules-world").group_names(),
    ["blockedAt", "heightAt", "terrainAt"]
  );
}

#[test]
fn the_made_up_world_is_the_size_the_case_files_take_it_to_be() {
  let world = MadeUpWorld::read();

  assert_eq!(
    (world.manifest.width_tiles, world.manifest.height_tiles),
    (SIDE_TILES, SIDE_TILES)
  );
  assert_eq!(world.manifest.terrains.len(), TERRAINS);
}

#[test]
fn the_rebuilt_world_answers_as_the_javascript_one_does() {
  let fixture = Fixture::tracked("rules-world");
  let world = MadeUpWorld::read();
  let sampler = world.sampler();

  fixture.check("heightAt", PLACE_CASES, |args| {
    sampler.height_at(args[0].number(), args[1].number()).into()
  });
  fixture.check("blockedAt", PLACE_CASES, |args| {
    sampler
      .blocked_at(args[0].number(), args[1].number())
      .into()
  });
  fixture.check("terrainAt", PLACE_CASES, |args| {
    sampler
      .terrain_at(args[0].number(), args[1].number())
      .into()
  });
}
