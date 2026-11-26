//! Where a place on the map is inside the chunk that draws it. Mirrors
//! `renderer/chunk-place.js`.

use world::{Manifest, WorldSampler};

/// A place relative to the corner of a chunk, in meters. Mirrors the `ChunkPlace` typedef
/// in chunk-place.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChunkPlace {
  /// East of the chunk's corner, in meters.
  pub x: f64,
  /// Height, in meters.
  pub y: f64,
  /// South of the chunk's corner, in meters.
  pub z: f64,
}

/// Says where a place on the map is, relative to the corner of the chunk in column `cx`
/// and row `cy`. `x` and `y` are across and down the map, in tiles, and `height` is how
/// high the place is, in tiles.
pub fn chunk_place(
  manifest: &Manifest,
  cx: i32,
  cy: i32,
  x: f64,
  y: f64,
  height: f64,
) -> ChunkPlace {
  let chunk_tiles = f64::from(manifest.chunk_tiles);
  let ts = manifest.tile_size_meters;

  ChunkPlace {
    x: (x - f64::from(cx) * chunk_tiles) * ts,
    y: height * ts,
    z: (y - f64::from(cy) * chunk_tiles) * ts,
  }
}

/// Says where the foot of something standing on the ground is, relative to the corner of
/// a chunk. `x` and `y` are across and down the map, in tiles.
pub fn standing_place(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  cx: i32,
  cy: i32,
  x: f64,
  y: f64,
) -> ChunkPlace {
  chunk_place(manifest, cx, cy, x, y, sampler.height_at(x, y))
}

/// Says whether a place, in tiles, is inside the chunk in column `cx` and row `cy`.
pub fn in_chunk(manifest: &Manifest, cx: i32, cy: i32, x: f64, y: f64) -> bool {
  let chunk_tiles = f64::from(manifest.chunk_tiles);

  (x / chunk_tiles).floor() == f64::from(cx) && (y / chunk_tiles).floor() == f64::from(cy)
}
