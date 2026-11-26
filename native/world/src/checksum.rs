//! The checksum the world manifest carries for each binary. Mirrors `sha256` in
//! `tools/precompute/writer.mjs`.

use sha2::{Digest, Sha256};

/// Lowercase hex SHA-256 of some bytes: 64 characters.
pub fn sha256_hex(bytes: &[u8]) -> String {
  Sha256::digest(bytes)
    .iter()
    .map(|byte| format!("{byte:02x}"))
    .collect()
}
