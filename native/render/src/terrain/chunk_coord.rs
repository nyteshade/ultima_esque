//! Which chunk of the map.

/// One chunk of the map, by column and row. Chunk 0,0 has the map's north-west corner; columns
/// count east and rows count south, as tiles do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkCoord {
  /// Chunk column, from 0 at the west edge.
  pub cx: u32,
  /// Chunk row, from 0 at the north edge.
  pub cy: u32,
}
