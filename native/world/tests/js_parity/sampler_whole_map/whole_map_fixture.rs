//! The whole-map fixture file.

use super::whole_map_pass::WholeMapPass;
use fixture_support::repository_root;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;

/// Where `npm run fixtures` writes the whole-map fixture, from the repository root. It
/// depends on the built world, so like the world it is in `build/` and not committed.
/// Same folder as `UNTRACKED_DIR` in `tools/fixtures/paths.mjs`.
const FIXTURE_PATH: &str = "build/fixtures/sampler-whole-map.json";

/// What `tools/fixtures/cases/sampler-whole-map.cases.mjs` writes: which world it
/// sampled, the recipe for the sample positions, and a digest of every row of answers.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WholeMapFixture {
  /// Folder of the world that was sampled, from the repository root.
  pub(crate) world_dir: String,
  /// SHA-256 of each of that world's binaries, by name, as its manifest gave them.
  pub(crate) world_files: BTreeMap<String, String>,
  /// Grid width, in vertices.
  pub(crate) vertex_width: u32,
  /// Grid height, in vertices.
  pub(crate) vertex_height: u32,
  /// Grid vertices along one side of a tile.
  pub(crate) vertices_per_tile: u32,
  /// Map width, in tiles.
  pub(crate) width_tiles: u32,
  /// Map height, in tiles.
  pub(crate) height_tiles: u32,
  /// A sample's pick is its column plus its row times this.
  pub(crate) row_stride: u32,
  /// Bytes one sample adds to a row before hashing.
  pub(crate) sample_bytes: usize,
  /// The sweeps.
  pub(crate) passes: Vec<WholeMapPass>,
}

impl WholeMapFixture {
  /// Reads the fixture from `build/fixtures/`.
  pub(crate) fn read() -> Self {
    let path = repository_root().join(FIXTURE_PATH);
    let text = fs::read_to_string(&path)
      .unwrap_or_else(|error| panic!("{}: {error}. Run \"npm run fixtures\".", path.display()));

    serde_json::from_str(&text)
      .unwrap_or_else(|error| panic!("{} is not a whole-map fixture: {error}", path.display()))
  }
}
