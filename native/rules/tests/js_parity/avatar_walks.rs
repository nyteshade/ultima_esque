//! `rules::avatar` against `renderer/avatar.js`: scripted walks over the made-up walking
//! world, replayed frame by frame.

use super::support::{replay_walks, walk_world};
use fixture_support::Fixture;

/// Walks in `avatar-walks.json`, how many of them never turn the camera and so are
/// compared bit for bit, and the frames in all of them, as `npm run fixtures` reports them
/// (each frame is one case in the walk's group, one in its heading group and one in its
/// altitude group).
const WALKS: usize = 14;
/// See [`WALKS`].
const EXACT_WALKS: usize = 12;
/// See [`WALKS`].
const FRAMES: usize = 5396;

#[test]
fn the_fixture_holds_three_groups_for_each_walk() {
  let fixture = Fixture::tracked("avatar-walks");
  let mut expected: Vec<String> = fixture
    .extra("walks")
    .list()
    .iter()
    .flat_map(|walk| {
      let name = walk.field("name").text();

      [
        name.to_owned(),
        format!("{name}: heading"),
        format!("{name}: altitude"),
      ]
    })
    .collect();

  expected.sort();

  assert_eq!(fixture.group_names(), expected);
  assert_eq!(expected.len(), WALKS * 3);
}

#[test]
fn every_scripted_walk_passes_through_the_same_places_and_ends_on_the_same_tile() {
  let replayed = replay_walks(&Fixture::tracked("avatar-walks"), &walk_world());

  assert_eq!(replayed.walks, WALKS);
  assert_eq!(replayed.exact, EXACT_WALKS);
  assert_eq!(replayed.frames, FRAMES);
}
