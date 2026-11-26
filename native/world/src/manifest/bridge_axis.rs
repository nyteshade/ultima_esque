//! A bridge's `axis` entry.

use serde::{Deserialize, Serialize};

/// Which way a bridge's deck runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BridgeAxis {
  /// East to west, written `ew`.
  #[serde(rename = "ew")]
  EastWest,
  /// North to south, written `ns`.
  #[serde(rename = "ns")]
  NorthSouth,
}
