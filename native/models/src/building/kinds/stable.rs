//! A stable.

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Opening, WallRef};
use super::super::room::RoomUse;
use super::super::wall_side::WallSide;
use super::garret::garret_wall;
use super::hall::HallSpec;
use super::town_house::side_stair;

/// A stable: 12 m square, as in the bailey of `rooms/keep-yard.js`, with a door two
/// horses pass in. Stalls 1.8 m wide down both sides of a 12 m stable stand a dozen
/// horses.
const SPEC: HallSpec = HallSpec {
  kind: BuildingKind::Stable,
  purpose: RoomUse::Stable,
  size: (12.0, 12.0),
  height: 3.2,
  wall: 0.2,
  door: DoorSize::HALL,
  window: (0.9, 0.8, 1.5),
  hearth: false,
  flagged: true,
  blind_back: true,
};

/// A stable: the stalls below, and over them a hay loft under the roof, reached by a
/// stair against the west wall.
#[must_use]
pub(in super::super) fn stable(style: &BuildingStyle) -> BuildingPlan {
  let roof = style.roof_over(SPEC.size.0, SPEC.size.1);
  let mut plan = SPEC.walls(style, &[SPEC.height, garret_wall(&roof)]);

  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::South),
    0,
    0.0,
    SPEC.door,
  ));
  plan.stairs.push(side_stair(&plan, 0));
  plan.whole_storey(0, SPEC.purpose);
  SPEC.windows(&mut plan);
  plan.garret(1, RoomUse::HayLoft);
  plan
}
