//! The manifest's `wrap` entry.

use serde::{Deserialize, Serialize};

/// Which axes of the map repeat at its edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WrapAxes {
  /// Walking off the east edge arrives at the west edge.
  pub x: bool,
  /// Walking off the south edge arrives at the north edge.
  pub y: bool,
}
