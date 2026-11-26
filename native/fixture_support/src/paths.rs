//! Where things are on disk, seen from this crate.

use std::path::{Path, PathBuf};

/// Steps from this crate's folder (`native/fixture_support`) up to the repository root.
const UP_TO_ROOT: &str = "../..";

/// The repository root: the folder that holds `native/`, `shared/` and `build/`.
pub fn repository_root() -> PathBuf {
  Path::new(env!("CARGO_MANIFEST_DIR")).join(UP_TO_ROOT)
}
