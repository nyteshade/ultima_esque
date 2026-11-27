//! A chapel.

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

/// A chapel: 12 m square, as in the town square of `rooms/town.js` (the sanctum inside
/// was 11 m square, which only a wall half a metre thick allows: here it is 0.7 and the
/// room 10.6). Walls 6 m, lancet windows.
const SPEC: HallSpec = HallSpec {
  kind: BuildingKind::Chapel,
  purpose: RoomUse::Nave,
  size: (12.0, 12.0),
  height: 6.0,
  wall: 0.7,
  door: DoorSize::HALL,
  window: (0.8, 3.0, 1.6),
  hearth: false,
  flagged: true,
  blind_back: true,
};

/// Depth of the chancel and of the vestries beside it, in metres from the back wall's
/// inside face to the middle of the vestries' front walls.
const CHANCEL: f64 = 3.3;

/// Half the width of the chancel, in metres to the middle of each vestry's wall: the
/// altar on its steps and a way round it.
const CHANCEL_HALF: f64 = 2.4;

/// A chapel: the nave inside the door; at the far end the chancel with the altar, open
/// to the nave, between a vestry and a sacristy, each with its door to the nave.
#[must_use]
pub(in super::super) fn chapel(style: &BuildingStyle) -> BuildingPlan {
  let mut plan = SPEC.walls(style, &[SPEC.height]);
  let (west, east, north, south) = plan.interior(0);
  let front_z = north + CHANCEL;

  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::South),
    0,
    0.0,
    SPEC.door,
  ));

  for side in [-1.0, 1.0] {
    let x = side * CHANCEL_HALF;
    let ends = if side < 0.0 { (west, x) } else { (x, east) };
    let front = plan.inside_wall(0, Axis::AlongX, front_z, ends);

    plan.inside_wall(0, Axis::AlongZ, x, (north, front_z));
    plan.try_opening(Opening::door(
      WallRef::Partition(front),
      0,
      f64::midpoint(ends.0, ends.1),
      DoorSize::HOUSE,
    ));
    plan.room(
      0,
      (
        if side < 0.0 { west } else { x + HALF_WALL },
        if side < 0.0 { x - HALF_WALL } else { east },
        north,
        front_z - HALF_WALL,
      ),
      RoomUse::Vestry,
    );
  }

  plan.room(
    0,
    (
      -CHANCEL_HALF + HALF_WALL,
      CHANCEL_HALF - HALF_WALL,
      north,
      front_z + HALF_WALL,
    ),
    RoomUse::Sanctum,
  );
  plan.room(0, (west, east, front_z + HALF_WALL, south), SPEC.purpose);
  SPEC.windows(&mut plan);
  plan
}
