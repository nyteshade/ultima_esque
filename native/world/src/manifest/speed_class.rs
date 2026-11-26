//! One entry of the manifest's `speedClasses` list.

use serde::{Deserialize, Serialize};

/// How fast one kind of ground lets the avatar move.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpeedClass {
  /// The class's name, such as `open` or `swim`.
  pub id: String,
  /// Speed as a share of open-ground speed: 1 is full speed, 0 does not move.
  pub multiplier: f64,
}
