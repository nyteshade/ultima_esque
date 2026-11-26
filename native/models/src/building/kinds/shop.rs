//! A shop: a front room on the street and a store behind.

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Opening, WallRef};
use super::super::partition::{Axis, Partition};
use super::super::room::{Room, RoomUse};
use super::super::wall_side::WallSide;

/// Frontage and depth of a shop over its walls, in metres: one burgage plot's width and
/// room behind the counter for a store.
const SIZE: (f64, f64) = (6.5, 8.0);

/// Height of the walls, floor to eaves, in metres.
const STOREY: f64 = 2.7;

/// How far behind the middle of the building the wall between shop and store is, in
/// metres: the shop gets the larger share.
const STORE_WALL: f64 = -1.2;

/// Where the door is along the front, in metres from its middle: to one side, leaving
/// the rest of the front for the shop window.
const DOOR_X: f64 = -1.7;

/// Where the shop window's middle is along the front, in metres.
const SHOP_WINDOW_X: f64 = 1.1;

/// Width and height of the shop window, in metres: wide enough to show wares in, with
/// the sill at counter height.
const SHOP_WINDOW: (f64, f64) = (1.8, 1.2);

/// A shop: the front room, with its wide window and the door beside it, and a store
/// behind an inside wall.
#[must_use]
pub(in super::super) fn shop(style: &BuildingStyle) -> BuildingPlan {
  let roof = style.roof_over(SIZE.0, SIZE.1);
  let mut plan = BuildingPlan::rect(
    BuildingKind::Shop,
    SIZE,
    &[STOREY],
    style.house_wall(),
    style,
    roof,
    false,
  );
  let (west, east, north, south) = plan.interior(0);
  let front = WallRef::Outer(WallSide::South);

  plan.partitions.push(Partition {
    storey: 0,
    axis: Axis::AlongX,
    at: STORE_WALL,
    from: west,
    to: east,
  });
  plan.try_opening(Opening::door(front, 0, DOOR_X, DoorSize::HOUSE));
  plan.try_opening(Opening::tall_window(
    front,
    0,
    SHOP_WINDOW_X,
    SHOP_WINDOW,
    super::super::opening::WINDOW_SILL,
  ));
  plan.try_opening(Opening::door(
    WallRef::Partition(0),
    0,
    east - 1.2,
    DoorSize::HOUSE,
  ));
  plan.rooms.push(Room {
    storey: 0,
    west,
    east,
    north: STORE_WALL,
    south,
    purpose: RoomUse::Shop,
  });
  plan.rooms.push(Room {
    storey: 0,
    west,
    east,
    north,
    south: STORE_WALL,
    purpose: RoomUse::Store,
  });

  for side in [WallSide::East, WallSide::North, WallSide::West] {
    plan.house_windows(side, 0);
  }

  plan
}
