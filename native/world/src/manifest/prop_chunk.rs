//! One entry of the manifest's `propChunks` list.

use serde::{Deserialize, Serialize};

/// Where one chunk's prop records are inside the props binary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PropChunk {
  /// Chunk column.
  pub cx: u32,
  /// Chunk row.
  pub cy: u32,
  /// Byte offset of the chunk's first record.
  pub offset: usize,
  /// How many records the chunk has.
  pub count: usize,
}
