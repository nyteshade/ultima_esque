//! A lord's great hall.

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Fill, Opening, WallRef};
use super::super::partition::Axis;
use super::super::room::RoomUse;
use super::super::wall_side::WallSide;
use super::divide::HALF_WALL;
use super::hall::HallSpec;

/// A lord's great hall: 26 by 14 m, as in the bailey of `rooms/keep-yard.js` (the room
/// inside, `rooms/great-hall.js`, was 18 by 13). Walls 0.9 m thick and 7.5 m to the
/// eaves; a great hall of the 13th century is about this size (Stokesay's is 16 by 9.5,
/// Winchester's 34 by 17).
const SPEC: HallSpec = HallSpec {
  kind: BuildingKind::GreatHall,
  purpose: RoomUse::GreatHall,
  size: (26.0, 14.0),
  height: 7.5,
  wall: 0.9,
  door: DoorSize::GREAT,
  window: (1.2, 3.6, 2.0),
  hearth: true,
  flagged: true,
  blind_back: true,
};

/// Width of the buttery and the pantry at the low end, in metres from the end wall's
/// inside face to the middle of the wall they open through.
const SERVICE: f64 = 3.6;

/// Width of the screens passage, in metres between the middles of its two walls: 3 m,
/// since the great door (2.4 m of doorway) opens into it.
const PASSAGE: f64 = 3.0;

/// Where the two arches in the screen are, in metres either side of the hall's middle
/// line, and their width and height: the pair of doorways every screens passage has.
const ARCHES: (f64, f64, f64) = (2.6, 1.6, 2.4);

/// A great hall: at the low (east) end the great door opens into the screens passage,
/// with a lesser door opposite; beyond the passage are the buttery and the pantry, and
/// through two arches in the screen is the hall itself, its hearth on the back wall and
/// its dais at the far end.
#[must_use]
pub(in super::super) fn great_hall(style: &BuildingStyle) -> BuildingPlan {
  let mut plan = SPEC.walls(style, &[SPEC.height]);
  let (west, east, north, south) = plan.interior(0);
  let service_x = east - SERVICE;
  let screen_x = service_x - PASSAGE;
  let passage_x = f64::midpoint(screen_x, service_x);

  plan.chimney_on(WallSide::North, f64::midpoint(west, screen_x));
  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::South),
    0,
    passage_x,
    SPEC.door,
  ));
  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::North),
    0,
    passage_x,
    DoorSize::HALL,
  ));

  let screen = plan.inside_wall(0, Axis::AlongZ, screen_x, (north, south));
  let service = plan.inside_wall(0, Axis::AlongZ, service_x, (north, south));

  plan.inside_wall(0, Axis::AlongX, 0.0, (service_x, east));

  for side in [-1.0, 1.0] {
    plan.try_opening(Opening {
      wall: WallRef::Partition(screen),
      storey: 0,
      along: side * ARCHES.0,
      sill: 0.0,
      width: ARCHES.1,
      height: ARCHES.2,
      fill: Fill::Open,
    });
    plan.try_opening(Opening::door(
      WallRef::Partition(service),
      0,
      side * south / 2.0,
      DoorSize::HOUSE,
    ));
  }

  plan.room(0, (west, screen_x - HALF_WALL, north, south), SPEC.purpose);
  plan.room(
    0,
    (screen_x + HALF_WALL, service_x - HALF_WALL, north, south),
    RoomUse::Corridor,
  );
  plan.room(
    0,
    (service_x + HALF_WALL, east, north, -HALF_WALL),
    RoomUse::Buttery,
  );
  plan.room(
    0,
    (service_x + HALF_WALL, east, HALF_WALL, south),
    RoomUse::Pantry,
  );
  SPEC.windows(&mut plan);
  plan
}
