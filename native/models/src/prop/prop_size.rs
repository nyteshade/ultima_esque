//! How big a prop is.

/// The size of one prop model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropSize {
  /// Its height at a record scale of 1, in metres. A prop record's scale multiplies it.
  pub reference_height: f64,
  /// The least and greatest height the real thing has, in metres. The reference height
  /// times the terrain catalog's scale range for the model must stay inside it.
  pub real_range: (f64, f64),
  /// The least and greatest scale the terrain catalog (`metadata/terrain-catalog.json`)
  /// places the model at.
  pub catalog_scale: (f64, f64),
}
