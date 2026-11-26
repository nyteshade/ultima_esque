//! The manifest's `files` entry.

use super::FileEntry;
use serde::{Deserialize, Serialize};

/// The four binaries that make up a world, beside its manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldFiles {
  /// Ground height per vertex: little-endian float32, row-major, in tiles above sea level.
  pub heights: FileEntry,
  /// Four terrain indices per vertex for every vertex, then four weights per vertex.
  pub materials: FileEntry,
  /// A blocked value per vertex for every vertex, then a speed class per vertex.
  pub walk: FileEntry,
  /// Prop records of ten bytes each, grouped by chunk.
  pub props: FileEntry,
}
