//! The places on each floor a walker must be able to stand at and get between.

use crate::math::Vec3;

use super::building_plan::BuildingPlan;
use super::opening::WallRef;
use super::partition::PARTITION_THICKNESS;
use super::standing_room::WALKER_RADIUS;

/// How far inside the wall a walker appears on coming in at a door, in metres from the
/// wall's inside face: a pace into the room, clear of the door's swing past its jamb.
pub const ENTRY_INSET: f64 = 1.0;

/// How far from an inside wall a walker stands before going through its door, in
/// metres: a walker's own radius and a hand's breadth.
const INNER_DOOR_STAND: f64 = WALKER_RADIUS + 0.15;

impl BuildingPlan {
  /// Where a walker appears on each storey when arriving: just inside each outside door
  /// on the ground floor, and at the head of each stair on the floors above. The first
  /// of the ground floor's is inside the front door.
  #[must_use]
  pub fn arrivals(&self, storey: usize) -> Vec<(f64, f64)> {
    let mut points = Vec::new();

    if storey == 0 {
      for opening in self.entrances() {
        if let Some(frame) = self.opening_frame(opening) {
          let (behind, _) = self.opening_reach(opening);
          let inside = frame.point(Vec3::Z * -(behind + ENTRY_INSET));

          points.push((inside.x, inside.z));
        }
      }
    }

    points.extend(self.stair_heads(storey));
    points
  }

  /// Every place on a storey a walker must be able to stand at and walk between: where
  /// they arrive, the foot of each stair up, and both sides of each inside door.
  #[must_use]
  pub fn waypoints(&self, storey: usize) -> Vec<(f64, f64)> {
    let mut points = self.arrivals(storey);

    points.extend(self.stair_feet(storey));

    for opening in &self.openings {
      if opening.storey == storey
        && opening.is_way_through()
        && matches!(opening.wall, WallRef::Partition(_))
        && let Some(frame) = self.opening_frame(opening)
      {
        for side in [-1.0, 1.0] {
          let stand =
            frame.point(Vec3::Z * (side * (PARTITION_THICKNESS / 2.0 + INNER_DOOR_STAND)));

          points.push((stand.x, stand.z));
        }
      }
    }

    points
  }
}
