//! How an opening sits in its wall: how far the wall reaches in front of and behind the
//! plane a door hangs in.

use super::building_plan::BuildingPlan;
use super::door::DOOR_SETBACK;
use super::door_mesh::FRAME_DEPTH;
use super::footprint::Footprint;
use super::opening::{Fill, Opening, WallRef};

impl BuildingPlan {
  /// How far the origin of an opening's frame stands out from the middle of its wall,
  /// in metres, toward the outside. An outside door is hung near the outside face, so
  /// that the wall shows outside as a shallow step and inside as a deep reveal; its
  /// frame's outer face stands [`DOOR_SETBACK`] in from that face. Every other opening
  /// is centred in its wall: a window is glazed near the outside face by its own rule,
  /// and a door between rooms hangs in a thin partition, where centring is right.
  ///
  /// A round tower's door keeps its frame on the chord across the inside face, where a
  /// flat frame meets both jambs of an opening whose sides splay outward; moved out
  /// along the radius it would stand clear of those sides and leave a gap beside it.
  #[must_use]
  pub fn frame_shift(&self, opening: &Opening) -> f64 {
    if !matches!(opening.fill, Fill::Door(_))
      || !self.is_outside(opening)
      || opening.wall == WallRef::Round
    {
      return 0.0;
    }

    let wall = self.wall_depth(opening);
    // Never so far in that the frame's inner face passes the wall's inner face: a thin
    // framed wall has only its own thickness to give.
    let setback = DOOR_SETBACK.min((wall - FRAME_DEPTH).max(0.0));

    wall / 2.0 - setback - FRAME_DEPTH / 2.0
  }

  /// How far the wall reaches behind (into the building) and ahead (out of it) of the
  /// origin of [`BuildingPlan::opening_frame`], in metres, at the opening's jambs. A
  /// straight wall is half its thickness each way, less the shift of an outside door's
  /// frame toward the outside face. A round tower's opening has its origin on the chord
  /// across the inside face, so nothing is behind it and the whole wall is ahead, less
  /// what the curve of the outside takes off at the jambs.
  #[must_use]
  pub fn opening_reach(&self, opening: &Opening) -> (f64, f64) {
    match (opening.wall, self.footprint) {
      (WallRef::Round, Footprint::Round { .. }) => {
        let outside = self.storey_radius(opening.storey);
        let inside = outside - self.wall_thickness;
        let half = opening.width / 2.0;
        let chord = inside * self.half_angle(opening).cos();

        (
          0.0,
          (outside * outside - half * half).max(0.0).sqrt() - chord,
        )
      }
      _ => {
        let half = self.wall_depth(opening) / 2.0;
        let shift = self.frame_shift(opening);

        (half + shift, half - shift)
      }
    }
  }

  /// True when the opening is in an outside wall, so one side of it is out of doors.
  #[must_use]
  pub fn is_outside(&self, opening: &Opening) -> bool {
    !matches!(opening.wall, WallRef::Partition(_))
  }
}
