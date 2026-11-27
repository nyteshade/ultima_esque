//! A barracks.

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Opening, WallRef};
use super::super::partition::Axis;
use super::super::room::RoomUse;
use super::super::wall_side::WallSide;
use super::divide::HALF_WALL;
use super::hall::HallSpec;

/// A barracks: 12 by 16 m, as in the bailey of `rooms/keep-yard.js` (the room inside,
/// `rooms/barracks.js`, was 15 by 10: wider than its own building). Walls 3.4 m.
const SPEC: HallSpec = HallSpec {
  kind: BuildingKind::Barracks,
  purpose: RoomUse::Dormitory,
  size: (12.0, 16.0),
  height: 3.4,
  wall: 0.6,
  door: DoorSize::HALL,
  window: (0.9, 1.2, 1.1),
  hearth: true,
  flagged: true,
  blind_back: false,
};

/// Depth of the guard room inside the door, in metres from the front wall's inside
/// face to the middle of the wall behind it: a table, the arms racks and the watch's
/// bench.
const GUARD_ROOM: f64 = 3.8;

/// A barracks: the door opens into the guard room, and a door in the wall behind it
/// into the dormitory, whose hearth is on the back wall.
#[must_use]
pub(in super::super) fn barracks(style: &BuildingStyle) -> BuildingPlan {
  let mut plan = SPEC.walls(style, &[SPEC.height]);
  let (west, east, north, south) = plan.interior(0);
  let wall_z = south - GUARD_ROOM;

  plan.chimney_on(WallSide::North, 0.0);
  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::South),
    0,
    0.0,
    SPEC.door,
  ));

  let wall = plan.inside_wall(0, Axis::AlongX, wall_z, (west, east));

  plan.try_opening(Opening::door(WallRef::Partition(wall), 0, 0.0, SPEC.door));
  plan.room(0, (west, east, north, wall_z - HALF_WALL), SPEC.purpose);
  plan.room(
    0,
    (west, east, wall_z + HALF_WALL, south),
    RoomUse::GuardRoom,
  );
  SPEC.windows(&mut plan);
  plan
}
