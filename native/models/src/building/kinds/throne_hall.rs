//! A throne hall.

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

/// A throne hall: 20 m wide and 38 m long, entered at one end with the throne at the
/// other, as an aisled hall is. Same size as in the great court of
/// `rooms/citadel-yard.js` (the room inside, `rooms/throne-hall.js`, was 22 by 20),
/// turned end on. Walls 1.2 m thick and 9.5 m to the eaves: Westminster Hall is 73 by 20.
const SPEC: HallSpec = HallSpec {
  kind: BuildingKind::ThroneHall,
  purpose: RoomUse::ThroneHall,
  size: (20.0, 38.0),
  height: 9.5,
  wall: 1.2,
  door: DoorSize::GREAT,
  window: (1.4, 4.5, 2.4),
  hearth: false,
  flagged: true,
  blind_back: true,
};

/// Depth of the antechambers inside the door, in metres from the front wall's inside
/// face to the middle of their back wall.
const ANTECHAMBER: f64 = 4.5;

/// Half the width of the way in between the antechambers, in metres to the middle of
/// each of their walls: 5 m across, twice the great door.
const WAY_IN_HALF: f64 = 2.5;

/// A throne hall: the great door in the south end opens between two antechambers into
/// the hall, which runs the length of the building to the throne against the blind
/// north wall.
#[must_use]
pub(in super::super) fn throne_hall(style: &BuildingStyle) -> BuildingPlan {
  let mut plan = SPEC.walls(style, &[SPEC.height]);
  let (west, east, north, south) = plan.interior(0);
  let back_z = south - ANTECHAMBER;

  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::South),
    0,
    0.0,
    SPEC.door,
  ));

  for side in [-1.0, 1.0] {
    let x = side * WAY_IN_HALF;
    let flank = plan.inside_wall(0, Axis::AlongZ, x, (back_z, south));
    let ends = if side < 0.0 { (west, x) } else { (x, east) };

    plan.inside_wall(0, Axis::AlongX, back_z, ends);
    plan.try_opening(Opening::door(
      WallRef::Partition(flank),
      0,
      f64::midpoint(back_z, south),
      DoorSize::HOUSE,
    ));
    plan.room(
      0,
      (
        if side < 0.0 { west } else { x + HALF_WALL },
        if side < 0.0 { x - HALF_WALL } else { east },
        back_z + HALF_WALL,
        south,
      ),
      RoomUse::Antechamber,
    );
  }

  plan.room(0, (west, east, north, back_z - HALF_WALL), SPEC.purpose);
  plan.room(
    0,
    (
      -WAY_IN_HALF + HALF_WALL,
      WAY_IN_HALF - HALF_WALL,
      back_z - HALF_WALL,
      south,
    ),
    RoomUse::Corridor,
  );
  SPEC.windows(&mut plan);
  plan
}
