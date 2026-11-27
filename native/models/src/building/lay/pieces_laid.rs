//! Up to which rung of detail a building's surfaces are laid piece by piece, and which
//! rung stands in for it whole.

use crate::detail::{Detail, Lod};

/// True when a building's surfaces are laid piece by piece at this rung: each stone,
/// tile, board and straw at its true size, at the near level and the rung after it
/// (to 30 m). Farther off a wall, a roof or a floor is one surface painted the mean
/// tone of its laid pieces and joints, on which the renderer draws its own coursed
/// grain at true scale (`Surface::Masonry`'s 25 cm courses, `Surface::Thatch`'s
/// stalks), so the courses do not change size where the rungs change. Pieces drawn
/// larger than life to keep their count down read as boulders and sticks.
pub(in super::super) fn pieces_are_laid(detail: Detail) -> bool {
  detail.lod == Lod::Near
}

/// True at the stand-in for the horizon: a block and a roof in the mean colours, with no
/// timber frame, chimney pot or other part on the outline. Every rung before it keeps
/// those parts however narrow on screen, so the outline and the share of each surface
/// hold until the stand-in.
pub(in super::super) fn is_stand_in(detail: Detail) -> bool {
  detail.lod == Lod::Horizon
}
