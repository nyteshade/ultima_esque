//! The manifest's `inputs` entry.

use serde::{Deserialize, Serialize};

/// Checksums of what the world was built from, so a stale world can be told from a
/// current one. Each is a lowercase hex SHA-256.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BuildInputs {
  /// Checksum of the 2D tile map.
  pub map_sha256: String,
  /// Checksum of the tile table.
  pub tile_table_sha256: String,
  /// Checksum of the terrain catalog.
  pub catalog_sha256: String,
  /// Checksum of the world config.
  pub config_sha256: String,
  /// Checksum of the table of site footprints, `metadata/site-footprints.json`.
  pub footprints_sha256: String,
  /// Where the tile map came from. The schema leaves this object open.
  pub source: serde_json::Value,
}
