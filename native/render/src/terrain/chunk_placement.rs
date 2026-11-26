//! Where one chunk is drawn this frame.

use super::chunk_coord::ChunkCoord;

/// A chunk in view and where its nearest copy sits relative to the camera. The map repeats, so
/// the same chunk is east of a camera near one edge and west of a camera near the other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChunkPlacement {
  /// Which chunk.
  pub chunk: ChunkCoord,
  /// How far east of the camera the chunk's north-west corner is, in tiles. Negative is west.
  pub east_tiles: f64,
  /// How far south of the camera the chunk's north-west corner is, in tiles. Negative is north.
  pub south_tiles: f64,
  /// Distance from the camera to the chunk's nearest edge along the further axis, in tiles.
  /// Negative when the camera is over the chunk. Chunks are built nearest first by this.
  pub reach_tiles: f64,
}
