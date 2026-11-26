//! A terrain's `water` entry.

use serde::{Deserialize, Serialize};

/// The water lying over a terrain. The schema leaves this object open, so entries this
/// build does not know are ignored instead of refused.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WaterSurface {
  /// Water colour as `#rrggbb`.
  pub color: String,
  /// How much the water hides the bed: 0 is clear, 1 is opaque.
  pub opacity: f64,
}
