//! One rung of a ladder of levels of detail.

use crate::model::Model;

/// One model of a [`crate::LodLadder`] and the distance it is for.
#[derive(Debug, Clone, PartialEq)]
pub struct LodRung {
  /// The nearest distance the rung is drawn from, in metres, in the picture the levels
  /// are worked out for (a renderer scales it by its own picture and detail setting, as
  /// it does [`crate::Lod::from_metres`]).
  pub from_metres: f64,
  /// How many times coarser than the nearest rung it is built: 1, 2, 4 and so on.
  pub coarsening: f64,
  /// The model.
  pub model: Model,
}
