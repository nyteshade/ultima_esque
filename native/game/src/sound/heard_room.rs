//! The room a hearer stands in, as the sound needs it.

use models::{BuildingKind, BuildingPlan, Piece};
use rules::interiors::DungeonStyle;
use rules::interiors::dungeon::DungeonLook;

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
  /// What a dungeon level is called where the room is one ("cavern", "crypt"), which the
  /// rules read for what is heard underground; `None` in a building.
  pub dungeon: Option<&'static str>,
}

impl HeardRoom {
  /// The room of a building built to `plan`.
  #[must_use]
  pub fn of(plan: &BuildingPlan) -> Self {
    Self {
      kind: plan.kind,
      dungeon: None,
      hearth: plan.furniture.iter().any(|placed| {
        matches!(
          placed.piece,
          Piece::Hearth { .. } | Piece::CookingHearth { .. }
        )
      }),
    }
  }

  /// A level of a dungeon of `style`: a stone floor, torches on the walls, and no weather
  /// heard falling.
  #[must_use]
  pub fn below(style: DungeonStyle) -> Self {
    Self {
      kind: BuildingKind::Cottage,
      hearth: false,
      dungeon: Some(DungeonLook::of(style).name),
    }
  }
}
