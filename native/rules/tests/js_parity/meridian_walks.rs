//! The phase 2 done condition: the same walk in both versions ends at the same tile.
//!
//! `tools/fixtures/cases/meridian-walks.cases.mjs` drives the JavaScript avatar and
//! collision along scripted walks over the real Meridian world; this replays the same
//! keys with `rules::avatar::step` over the same world file.

use std::path::Path;

use super::support::replay_walks;
use fixture_support::{Fixture, repository_root};
use world::World;

/// Walks in `meridian-walks.json`, how many of them never turn the camera and so are
/// compared bit for bit, and the frames in all of them, as `npm run fixtures` reports
/// them.
const WALKS: usize = 8;
/// See [`WALKS`].
const EXACT_WALKS: usize = 7;
/// See [`WALKS`].
const FRAMES: usize = 9940;

/// The world the fixture was walked over, loaded with its checksums verified.
fn fixture_world(fixture: &Fixture) -> World {
  let folder = repository_root().join(Path::new(fixture.extra("worldDir").text()));
  let world = World::load(&folder).unwrap();
  let hashes = fixture.extra("worldFiles");
  let files = &world.manifest.files;

  // The fixture is only the specification of this world: a rebuilt world needs
  // `npm run fixtures` again.
  for (name, entry) in [
    ("heights", &files.heights),
    ("materials", &files.materials),
    ("walk", &files.walk),
    ("props", &files.props),
  ] {
    assert_eq!(
      hashes.field(name).text(),
      entry.sha256,
      "the fixture was walked over another {name} file: run \"npm run fixtures\""
    );
  }

  world
}

#[test]
fn every_walk_over_meridian_passes_through_the_same_places_and_ends_on_the_same_tile() {
  let fixture = Fixture::untracked("meridian-walks");
  let replayed = replay_walks(&fixture, &fixture_world(&fixture));

  assert_eq!(replayed.walks, WALKS);
  assert_eq!(replayed.exact, EXACT_WALKS);
  assert_eq!(replayed.frames, FRAMES);
}
