//! A manifest with nothing in it, for the made-up worlds to fill in.

use serde_json::Value;
use world::{
  BuildInputs, FileEntry, Manifest, Terrain, WORLD_FORMAT, WORLD_VERSION, WorldFiles, WrapAxes,
};

/// A manifest of a world of no size that wraps both ways: no terrains, no landmarks, no
/// files. A made-up world sets the entries its fixture carries and leaves the rest.
pub(crate) fn blank_manifest() -> Manifest {
  let empty = || FileEntry {
    path: String::new(),
    bytes: 0,
    sha256: String::new(),
    format: String::new(),
  };

  Manifest {
    format: WORLD_FORMAT.to_owned(),
    version: WORLD_VERSION,
    game: "fixture".to_owned(),
    map: String::new(),
    width_tiles: 0,
    height_tiles: 0,
    tile_size_meters: 0.0,
    vertices_per_tile: 0,
    vertex_width: 0,
    vertex_height: 0,
    sea_level: 0.0,
    wrap: WrapAxes { x: true, y: true },
    chunk_tiles: 0,
    terrains: Vec::new(),
    speed_classes: Vec::new(),
    models: Vec::new(),
    landmarks: Vec::new(),
    bridges: Vec::new(),
    files: WorldFiles {
      heights: empty(),
      materials: empty(),
      walk: empty(),
      props: empty(),
    },
    prop_chunks: Vec::new(),
    prop_record_bytes: 0,
    inputs: BuildInputs {
      map_sha256: String::new(),
      tile_table_sha256: String::new(),
      catalog_sha256: String::new(),
      config_sha256: String::new(),
      footprints_sha256: String::new(),
      source: Value::Null,
    },
  }
}

/// A terrain with this catalog ID and colour, and nothing else the rules read.
pub(crate) fn terrain(id: &str, color: &str) -> Terrain {
  Terrain {
    id: id.to_owned(),
    material: String::new(),
    color: color.to_owned(),
    water: None,
  }
}
