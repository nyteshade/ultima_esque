//! A shop: the shop on the street, a workroom and a store behind, rooms above.

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Opening, WallRef};
use super::super::partition::Axis;
use super::super::room::RoomUse;
use super::super::stair::{STAIR_WIDTH, Stair};
use super::super::wall_side::WallSide;
use super::divide::HALF_WALL;

/// Frontage and depth of a shop over its walls, in metres: a burgage plot and a half
/// wide (7.5 m at most), which the stair along the back of the shop needs from end to
/// end, and two rooms deep.
const SIZE: (f64, f64) = (7.5, 8.0);

/// Height of each storey, floor to floor, in metres: as a town house's.
const STOREYS: [f64; 2] = [2.7, 2.5];

/// Depth of the rooms behind the shop, in metres from the back wall's inside face to
/// the middle of the wall behind the shop: the stair's width and a workroom 2.8 m deep.
const BACK: f64 = 3.9;

/// Width of the workroom, in metres from the west wall's inside face to the middle of
/// the wall between it and the store.
const WORKROOM: f64 = 3.5;

/// Where the door is along the front, in metres from the west wall's inside face: to
/// one side, leaving the rest of the front for the shop window.
const DOOR_FROM_WEST: f64 = 0.9;

/// Width and height of the shop window, in metres: wide enough to show wares in, with
/// the sill at counter height.
const SHOP_WINDOW: (f64, f64) = (1.8, 1.2);

/// How far from the west wall's inside face the stair's bottom step is, in metres: the
/// door from the shop opens beside it, with a walker's width between its jamb and the
/// first step.
const STAIR_FOOT: f64 = 1.5;

/// How far the middle of a door stands from the end of the wall it is in, in metres.
const DOOR_FROM_END: f64 = 0.8;

/// A shop: the front room with the street door at its west end, beside the door
/// through to the back, and its wide window before the counter; behind it a workroom
/// with the hearth and a store with the yard door; a stair along the back of the shop
/// wall to a living room over the shop and a bedchamber over the back. What it sells is
/// chosen with its furniture.
#[must_use]
pub(in super::super) fn shop(style: &BuildingStyle) -> BuildingPlan {
  let roof = style.roof_over(SIZE.0, SIZE.1);
  let mut plan = BuildingPlan::rect(
    BuildingKind::Shop,
    SIZE,
    &STOREYS,
    style.house_wall(),
    style,
    roof,
    false,
  );
  let (west, east, north, south) = plan.interior(0);
  let front = WallRef::Outer(WallSide::South);
  let wall_z = north + BACK;
  let divider_x = west + WORKROOM;
  let stair_z = wall_z - HALF_WALL - STAIR_WIDTH / 2.0;
  let foot_x = west + STAIR_FOOT;

  plan.chimney_on(WallSide::North, f64::midpoint(west, divider_x));
  plan.try_opening(Opening::door(
    front,
    0,
    west + DOOR_FROM_WEST,
    DoorSize::HOUSE,
  ));
  plan.try_opening(Opening::tall_window(
    front,
    0,
    east - 0.4 - SHOP_WINDOW.0 / 2.0,
    SHOP_WINDOW,
    super::super::opening::WINDOW_SILL,
  ));
  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::North),
    0,
    east - 1.0,
    DoorSize::HOUSE,
  ));
  plan.stairs.push(Stair::Straight {
    from_storey: 0,
    foot_x,
    foot_z: stair_z,
    toward: WallSide::East,
  });

  let behind = plan.inside_wall(0, Axis::AlongX, wall_z, (west, east));
  let divider = plan.inside_wall(
    0,
    Axis::AlongZ,
    divider_x,
    (north, stair_z - STAIR_WIDTH / 2.0),
  );
  let above = plan.inside_wall(1, Axis::AlongX, wall_z, (west, east));

  plan.try_opening(Opening::door(
    WallRef::Partition(behind),
    0,
    west + DOOR_FROM_END,
    DoorSize::HOUSE,
  ));
  plan.try_opening(Opening::door(
    WallRef::Partition(divider),
    0,
    north + 1.9,
    DoorSize::HOUSE,
  ));
  plan.try_opening(Opening::door(
    WallRef::Partition(above),
    1,
    east - DOOR_FROM_END,
    DoorSize::HOUSE,
  ));
  plan.room(0, (west, east, wall_z + HALF_WALL, south), RoomUse::Shop);
  plan.room(
    0,
    (west, divider_x - HALF_WALL, north, wall_z - HALF_WALL),
    RoomUse::Workroom,
  );
  plan.room(
    0,
    (divider_x + HALF_WALL, east, north, wall_z - HALF_WALL),
    RoomUse::Store,
  );
  plan.room(1, (west, east, wall_z + HALF_WALL, south), RoomUse::Living);
  plan.room(1, (west, east, north, wall_z - HALF_WALL), RoomUse::Bedroom);

  for side in [WallSide::East, WallSide::North, WallSide::West] {
    plan.house_windows(side, 0);
  }

  for side in WallSide::ALL {
    plan.house_windows(side, 1);
  }

  plan
}
