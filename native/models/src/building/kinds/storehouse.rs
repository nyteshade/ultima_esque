//! A storehouse: the two-storey granary and store of a keep or a quay.

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Opening, WallRef};
use super::super::room::RoomUse;
use super::super::wall_side::WallSide;
use super::town_house::side_stair;

/// Length and depth of a storehouse over its walls, in metres. Medieval granaries and
/// quay warehouses are 7 to 9 m across (one span of floor beam on a row of posts) and
/// 10 to 20 m long; this is a small one, 12 by 8.
const SIZE: (f64, f64) = (12.0, 8.0);

/// Height of each storey, floor to floor, in metres: 3.2 below, for casks stacked two
/// high and a man with a sack on his shoulder, and 2.8 on the grain floor.
const STOREYS: [f64; 2] = [3.2, 2.8];

/// Where the ventilation slits are along the long walls, in metres from the middle.
const SLITS: [f64; 2] = [-4.0, 4.0];

/// A storehouse: a store for casks, bales and crates below, behind a double door, and
/// a grain floor above reached by a stair against the west wall. Narrow slits air both
/// floors and keep thieves out.
#[must_use]
pub(in super::super) fn storehouse(style: &BuildingStyle) -> BuildingPlan {
  let roof = style.roof_over(SIZE.0, SIZE.1);
  let mut plan = BuildingPlan::rect(
    BuildingKind::Storehouse,
    SIZE,
    &STOREYS,
    style.house_wall(),
    style,
    roof,
    true,
  );

  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::South),
    0,
    0.0,
    DoorSize::HALL,
  ));
  plan.stairs.push(side_stair(&plan, 0));
  plan.whole_storey(0, RoomUse::Store);
  plan.whole_storey(1, RoomUse::Granary);

  for storey in 0..STOREYS.len() {
    for side in [WallSide::South, WallSide::North] {
      for along in SLITS {
        plan.try_opening(Opening::slit(WallRef::Outer(side), storey, along));
      }
    }

    plan.try_opening(Opening::slit(WallRef::Outer(WallSide::East), storey, 0.0));
  }

  plan
}
