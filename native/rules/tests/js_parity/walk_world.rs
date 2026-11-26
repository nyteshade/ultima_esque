//! The made-up walking world itself: the Rust tests must have rebuilt the same world the
//! JavaScript collision and movement were run over, or none of their tests means anything.

use super::support::{sampler_of, walk_world};
use fixture_support::Fixture;

/// Cases in each group of `walk-world.json`, as `npm run fixtures` reports them.
const PLACE_CASES: usize = 169;

#[test]
fn the_fixture_holds_the_groups_these_tests_cover() {
  assert_eq!(
    Fixture::tracked("walk-world").group_names(),
    ["blockedAt", "heightAt", "speedClassAt"]
  );
}

#[test]
fn the_rebuilt_world_answers_as_the_javascript_one_does() {
  let fixture = Fixture::tracked("walk-world");
  let world = walk_world();
  let sampler = sampler_of(&world);

  fixture.check("heightAt", PLACE_CASES, |args| {
    sampler.height_at(args[0].number(), args[1].number()).into()
  });
  fixture.check("blockedAt", PLACE_CASES, |args| {
    sampler
      .blocked_at(args[0].number(), args[1].number())
      .into()
  });
  fixture.check("speedClassAt", PLACE_CASES, |args| {
    sampler
      .speed_class_at(args[0].number(), args[1].number())
      .into()
  });
}

#[test]
fn the_rebuilt_world_has_places_bridges_and_props_to_walk_into() {
  let world = walk_world();

  assert_eq!(world.manifest.landmarks.len(), 9);
  assert_eq!(world.manifest.bridges.len(), 6);
  assert_eq!(world.manifest.prop_chunks.len(), 9);
  assert_eq!(world.chunk_props(2, 2).unwrap().len(), 14);
}
