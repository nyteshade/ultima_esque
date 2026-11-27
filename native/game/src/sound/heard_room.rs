//! The room a hearer stands in, as the sound needs it.

use models::{BuildingKind, BuildingPlan, Piece};

/// The room a hearer stands in: the kind of building, whose name the rules read for what
/// is heard there, and whether the building's plan has a hearth, the only fire a roofed
/// room is heard to have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeardRoom {
  /// The kind of building the room is in.
  pub kind: BuildingKind,
  /// True where the building's plan has a hearth: a hearth in a room, or a kitchen's
  /// cooking hearth.
  pub hearth: bool,
}

impl HeardRoom {
  /// The room of a building built to `plan`.
  #[must_use]
  pub fn of(plan: &BuildingPlan) -> Self {
    Self {
      kind: plan.kind,
      hearth: plan.furniture.iter().any(|placed| {
        matches!(
          placed.piece,
          Piece::Hearth { .. } | Piece::CookingHearth { .. }
        )
      }),
    }
  }
}
