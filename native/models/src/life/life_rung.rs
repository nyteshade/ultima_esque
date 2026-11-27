//! One step of detail of a living thing.

use super::life_mesh::LifeMesh;

/// A living thing's mesh at one step of detail, and the distance it is for.
#[derive(Debug, Clone, PartialEq)]
pub struct LifeRung {
  /// The nearest distance the rung is drawn from, in metres, in the picture the levels
  /// are worked out for (as `LodRung::from_metres`).
  pub from_metres: f64,
  /// The mesh, each corner given from its own bone's pivot.
  pub mesh: LifeMesh,
}
