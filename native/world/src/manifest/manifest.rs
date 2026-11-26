//! The top level of `manifest.json`.

use super::{Bridge, BuildInputs, Landmark, PropChunk, SpeedClass, Terrain, WorldFiles, WrapAxes};
use serde::{Deserialize, Serialize};

/// The `format` this build reads. Same value as the check in `shared/world-loader.mjs`.
pub const WORLD_FORMAT: &str = "overland-world";

/// The `version` this build reads. Same value as the check in `shared/world-loader.mjs`.
pub const WORLD_VERSION: u32 = 1;

/// The index of one precomputed world: its size, what its numbers mean, where its
/// binaries are and what they must hash to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Manifest {
  /// Always [`WORLD_FORMAT`].
  pub format: String,
  /// Always [`WORLD_VERSION`].
  pub version: u32,
  /// Which game's tile table the world was built from, such as `meridian`.
  pub game: String,
  /// Which map of that game.
  pub map: String,
  /// Map width, in tiles.
  pub width_tiles: u32,
  /// Map height, in tiles.
  pub height_tiles: u32,
  /// Side of one tile, in meters.
  pub tile_size_meters: f64,
  /// Grid vertices along one side of a tile.
  pub vertices_per_tile: u32,
  /// Grid width, in vertices: `width_tiles * vertices_per_tile`.
  pub vertex_width: u32,
  /// Grid height, in vertices: `height_tiles * vertices_per_tile`.
  pub vertex_height: u32,
  /// Height of the sea surface, in tiles.
  pub sea_level: f64,
  /// Which axes repeat at the map's edges.
  pub wrap: WrapAxes,
  /// Side of one chunk, in tiles. Props are grouped by chunk.
  pub chunk_tiles: u32,
  /// Terrain kinds. A terrain index in the materials grid is a position in this list.
  pub terrains: Vec<Terrain>,
  /// Movement speed classes. A value in the walk grid is a position in this list.
  pub speed_classes: Vec<SpeedClass>,
  /// Prop model names. A prop record's model is a position in this list.
  pub models: Vec<String>,
  /// Places that stand on the map: towns, keeps, caves, waystones.
  pub landmarks: Vec<Landmark>,
  /// Bridges, one per bridge tile.
  pub bridges: Vec<Bridge>,
  /// The four binaries beside the manifest.
  pub files: WorldFiles,
  /// Where each chunk's prop records are inside the props binary.
  pub prop_chunks: Vec<PropChunk>,
  /// Size of one prop record, in bytes.
  pub prop_record_bytes: usize,
  /// Checksums of what the world was built from.
  pub inputs: BuildInputs,
}
