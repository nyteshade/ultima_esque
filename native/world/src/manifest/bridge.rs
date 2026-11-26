//! One entry of the manifest's `bridges` list.

use super::BridgeAxis;
use serde::{Deserialize, Serialize};

/// One tile of bridge.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Bridge {
  /// Tile column.
  pub x: u32,
  /// Tile row.
  pub y: u32,
  /// Which way the deck runs.
  pub axis: BridgeAxis,
  /// Height of the deck, in tiles above sea level.
  pub deck_height: f64,
}
