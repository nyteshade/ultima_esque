//! The furniture of a plan as it stands: where each piece blocks a walker.

use crate::math::Vec3;
use crate::model::Collider;

use super::building_plan::BuildingPlan;
use super::placed::Placed;

/// The outline with which a placed piece blocks a walker, in the building's space, or
/// `None` for a piece that is walked over, hangs on a wall or stands on a table.
pub(super) fn floor_collider(plan: &BuildingPlan, placed: &Placed) -> Option<Collider> {
  let floor = plan.floor_level(placed.storey) + placed.lift;

  placed
    .piece
    .collider()
    .map(|collider| collider.placed(placed.turn, Vec3::new(placed.x, floor, placed.z)))
}
