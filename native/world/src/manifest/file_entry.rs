//! One entry of the manifest's `files`.

use serde::{Deserialize, Serialize};

/// Where one binary is and what it must contain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileEntry {
  /// File name, relative to the world folder.
  pub path: String,
  /// Exact size, in bytes.
  pub bytes: u64,
  /// Lowercase hex SHA-256 of the whole file: 64 characters.
  pub sha256: String,
  /// A sentence describing the layout, for people.
  pub format: String,
}
