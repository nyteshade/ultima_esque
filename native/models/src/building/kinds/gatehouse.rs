//! A gatehouse: a passage through a wall, with a guard room over it.

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Fill, Opening, WallRef};
use super::super::partition::Axis;
use super::super::roof::{Roof, RoofForm};
use super::super::room::RoomUse;
use super::super::wall_side::WallSide;
use super::divide::HALF_WALL;
use super::town_house::side_stair;

/// Width and depth of the gatehouse over its walls, in metres: a passage a cart goes
/// through with a stair beside it, and 11 m deep, since the stair to the guard room
/// climbs 4.4 m in a 6 m run along the passage. Gate passages of 10 to 15 m are usual.
const SIZE: (f64, f64) = (10.0, 11.0);

/// Thickness of the walls, in metres.
const WALL: f64 = 1.2;

/// Height of each storey, floor to floor, in metres: a 4.4 m passage, for a loaded cart
/// under the gate's 3.2 m leaves and its lintel, and a 3.2 m guard room.
const STOREYS: [f64; 2] = [4.4, 3.2];

/// Where the gate is along the front, in metres from the middle: to the east, leaving
/// the west side of the passage for the stair.
const GATE_X: f64 = 1.0;

/// Depth of the portcullis chamber over the gate, in metres from the front wall's
/// inside face to the middle of the wall behind it: the windlass and room to walk its
/// bars round.
const WINDLASS_ROOM: f64 = 3.2;

/// Where the arrow slits of the guard room are along each wall, in metres.
const SLITS: [f64; 2] = [-2.0, 2.0];

/// A gatehouse: gates in the front wall, an open arch the same size in the back, the
/// passage between them, and above, reached by a stair against the west wall, a guard
/// room and before it the chamber the portcullis is wound up from, under battlements.
#[must_use]
pub(in super::super) fn gatehouse(style: &BuildingStyle) -> BuildingPlan {
  let roof = Roof {
    form: RoofForm::Battlements,
    cover: style.cover,
  };
  let mut plan = BuildingPlan::rect(
    BuildingKind::Gatehouse,
    SIZE,
    &STOREYS,
    WALL,
    style,
    roof,
    true,
  );
  let gate = Opening::door(WallRef::Outer(WallSide::South), 0, GATE_X, DoorSize::GATE);

  plan.try_opening(gate);
  plan.try_opening(Opening {
    wall: WallRef::Outer(WallSide::North),
    fill: Fill::Open,
    ..gate
  });
  plan.stairs.push(side_stair(&plan, 0));
  plan.whole_storey(0, RoomUse::Corridor);

  let (west, east, north, south) = plan.interior(1);
  let wall_z = south - WINDLASS_ROOM;
  let wall = plan.inside_wall(1, Axis::AlongX, wall_z, (west, east));

  plan.try_opening(Opening::door(
    WallRef::Partition(wall),
    1,
    GATE_X,
    DoorSize::HOUSE,
  ));
  plan.room(
    1,
    (west, east, north, wall_z - HALF_WALL),
    RoomUse::GuardRoom,
  );
  plan.room(
    1,
    (west, east, wall_z + HALF_WALL, south),
    RoomUse::WindlassRoom,
  );

  for side in WallSide::ALL {
    for along in SLITS {
      plan.try_opening(Opening::slit(WallRef::Outer(side), 1, along));
    }
  }

  plan
}
