//! How an opening sits in its wall: how far the wall reaches in front of and behind the
//! plane a door hangs in.

use super::building_plan::BuildingPlan;
use super::footprint::Footprint;
use super::opening::{Opening, WallRef};

impl BuildingPlan {
  /// How far the wall reaches behind (into the building) and ahead (out of it) of the
  /// origin of [`BuildingPlan::opening_frame`], in metres, at the opening's jambs. A
  /// straight wall is half its thickness each way. A round tower's opening has its
  /// origin on the chord across the inside face, so nothing is behind it and the whole
  /// wall is ahead, less what the curve of the outside takes off at the jambs.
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

        (half, half)
      }
    }
  }

  /// True when the opening is in an outside wall, so one side of it is out of doors.
  #[must_use]
  pub fn is_outside(&self, opening: &Opening) -> bool {
    !matches!(opening.wall, WallRef::Partition(_))
  }
}
