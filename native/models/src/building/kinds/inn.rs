//! An inn: a tap room below and a guest chamber above.

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Opening, WallRef};
use super::super::room::RoomUse;
use super::super::wall_side::WallSide;
use super::town_house::side_stair;

/// Length and depth of an inn over its walls, in metres. Same values as the inn in
/// `renderer/interiors/rooms/town.js`, seen from the street: 14 by 9. (Its tap room in
/// `rooms/inn.js` was 14 by 11 inside, larger than the building it was in.)
const SIZE: (f64, f64) = (14.0, 9.0);

/// Height of each storey, floor to floor, in metres: a 3 m tap room, high enough to
/// keep pipe smoke off the heads, and 2.7 m of guest chamber.
const STOREYS: [f64; 2] = [3.0, 2.7];

/// An inn: the tap room fills the ground floor, with the hearth on the east wall and a
/// double door on the street; a stair against the west wall climbs to the guests'
/// chamber.
#[must_use]
pub(in super::super) fn inn(style: &BuildingStyle) -> BuildingPlan {
  let roof = style.roof_over(SIZE.0, SIZE.1);
  let mut plan = BuildingPlan::rect(
    BuildingKind::Inn,
    SIZE,
    &STOREYS,
    style.house_wall(),
    style,
    roof,
    false,
  );

  plan.chimney_on(WallSide::East, 0.0);
  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::South),
    0,
    0.0,
    DoorSize::HALL,
  ));
  plan.stairs.push(side_stair(&plan, 0));
  plan.whole_storey(0, RoomUse::TapRoom);
  plan.whole_storey(1, RoomUse::Bedroom);

  for storey in 0..STOREYS.len() {
    for side in WallSide::ALL {
      plan.house_windows(side, storey);
    }
  }

  plan
}
