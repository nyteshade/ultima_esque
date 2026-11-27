//! A landmark's `gate` entry.

use serde::{Deserialize, Serialize};

/// The gateway of a walled settlement. Its wall is in the walk grid, open here.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Gate {
  /// The middle of the gateway's threshold, on the wall's outer face: across the map, in
  /// tiles.
  pub x: f64,
  /// The same down the map.
  pub y: f64,
  /// The gateway's clear width, in tiles.
  pub width_tiles: f64,
}
