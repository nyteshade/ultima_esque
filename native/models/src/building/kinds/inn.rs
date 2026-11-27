//! An inn: tap room, kitchen and store below, guest chambers above, a garret over all.

use crate::number::{real, whole};

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::chimney::{CHIMNEY_SIDE, Chimney};
use super::super::door::DoorSize;
use super::super::opening::{Opening, WallRef};
use super::super::partition::Axis;
use super::super::room::RoomUse;
use super::super::wall_side::WallSide;
use super::divide::HALF_WALL;
use super::garret::garret_wall;
use super::town_house::side_stair;

/// Length and depth of an inn over its walls, in metres. Same values as the inn in
/// `renderer/interiors/rooms/town.js`, seen from the street: 14 by 9. (Its tap room in
/// `rooms/inn.js` was 14 by 11 inside, larger than the building it was in.)
const SIZE: (f64, f64) = (14.0, 9.0);

/// Height of the two full storeys, floor to floor, in metres: a 3 m tap room, high
/// enough to keep pipe smoke off the heads, and 2.7 m of guest chambers.
const STOREYS: [f64; 2] = [3.0, 2.7];

/// Width of the kitchen and store at the east end, in metres from the end wall's inside
/// face to the middle of the wall that parts them from the tap room.
const SERVICE: f64 = 4.3;

/// Depth of the kitchen, in metres from the back wall's inside face to the middle of
/// the wall between it and the store.
const KITCHEN: f64 = 4.9;

/// How far from the back wall's inside face the chimney stands on the wall between tap
/// room and kitchen, in metres: the great hearth and the cooking hearth stand back to
/// back under it, clear of the door beside them and, on the floor above, of the door
/// of the chamber the stack rises through.
const STACK_FROM_BACK: f64 = 1.15;

/// How far from the back wall the door between tap room and kitchen is, and how far
/// from the front wall the door to the store, in metres.
const SERVICE_DOORS: (f64, f64) = (4.0, 1.3);

/// Width of the hall at each end of the upper floor that a stair comes up into or
/// leaves from, in metres from the end wall's inside face to the middle of its wall: the
/// flight and a way past it.
const STAIR_HALL: f64 = 2.3;

/// Half the width of the passage down the middle of the upper floor, in metres to the
/// middle of each of its walls: a way 1.45 m in the clear, so whoever steps a pace out
/// of a chamber's door is not against the wall opposite, and two pass.
const PASSAGE_HALF: f64 = 0.8;

/// The least width of a guest chamber, in metres: a bed's length and a way round its
/// foot.
const CHAMBER_WIDTH: f64 = 2.8;

/// How far from the middle of its chamber a chamber's door is, in metres: to one side,
/// so the bed has the wall opposite.
const DOOR_ASIDE: f64 = 0.6;

/// An inn. Below: the tap room with the street door and the stair, and behind a wall at
/// the east end the kitchen and the store, the tap room's great hearth and the kitchen's
/// cooking hearth back to back under one stack. Above: a passage between two rows of
/// chambers, a hall at each end for the stairs. Over all, a garret.
#[must_use]
pub(in super::super) fn inn(style: &BuildingStyle) -> BuildingPlan {
  let roof = style.roof_over(SIZE.0, SIZE.1);
  let mut plan = BuildingPlan::rect(
    BuildingKind::Inn,
    SIZE,
    &[STOREYS[0], STOREYS[1], garret_wall(&roof)],
    style.house_wall(),
    style,
    roof,
    false,
  );
  let (west, east, north, south) = plan.interior(0);
  let wall_x = east - SERVICE;
  let cross_z = north + KITCHEN;

  plan.chimney = Some(Chimney {
    x: wall_x,
    z: north + STACK_FROM_BACK,
    side: CHIMNEY_SIDE,
    top: plan.stack_top(),
  });
  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::South),
    0,
    0.0,
    DoorSize::HALL,
  ));
  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::North),
    0,
    east - 1.2,
    DoorSize::HOUSE,
  ));

  let service = plan.inside_wall(0, Axis::AlongZ, wall_x, (north, south));
  let cross = plan.inside_wall(0, Axis::AlongX, cross_z, (wall_x, east));

  for z in [north + SERVICE_DOORS.0, south - SERVICE_DOORS.1] {
    plan.try_opening(Opening::door(
      WallRef::Partition(service),
      0,
      z,
      DoorSize::HOUSE,
    ));
  }

  plan.try_opening(Opening::door(
    WallRef::Partition(cross),
    0,
    east - 1.0,
    DoorSize::HOUSE,
  ));
  plan.stairs.push(side_stair(&plan, 0));
  plan.stairs.push(side_stair(&plan, 1));
  plan.room(
    0,
    (west, wall_x - HALF_WALL, north, south),
    RoomUse::TapRoom,
  );
  plan.room(
    0,
    (wall_x + HALF_WALL, east, north, cross_z - HALF_WALL),
    RoomUse::Kitchen,
  );
  plan.room(
    0,
    (wall_x + HALF_WALL, east, cross_z + HALF_WALL, south),
    RoomUse::Store,
  );
  chambers(&mut plan);

  for storey in 0..STOREYS.len() {
    for side in WallSide::ALL {
      plan.house_windows(side, storey);
    }
  }

  plan.garret(2, RoomUse::Garret);
  plan
}

/// The upper floor: a hall at each end, the passage between them, and a row of chambers
/// down each side of it, the last on the south side being the innkeeper's.
fn chambers(plan: &mut BuildingPlan) {
  let (west, east, north, south) = plan.interior(1);
  let (hall_west, hall_east) = (west + STAIR_HALL, east - STAIR_HALL);
  let count = whole((hall_east - hall_west) / CHAMBER_WIDTH).max(1);
  let span = (hall_east - hall_west) / real(count);

  for x in [hall_west, hall_east] {
    plan.inside_wall(1, Axis::AlongZ, x, (north, -PASSAGE_HALF));
    plan.inside_wall(1, Axis::AlongZ, x, (PASSAGE_HALF, south));
  }

  plan.room(
    1,
    (west, hall_west - HALF_WALL, north, south),
    RoomUse::Corridor,
  );
  plan.room(
    1,
    (hall_east + HALF_WALL, east, north, south),
    RoomUse::Corridor,
  );
  plan.room(
    1,
    (
      hall_west - HALF_WALL,
      hall_east + HALF_WALL,
      -PASSAGE_HALF + HALF_WALL,
      PASSAGE_HALF - HALF_WALL,
    ),
    RoomUse::Corridor,
  );

  for (side, ends) in [(-1.0, (north, -PASSAGE_HALF)), (1.0, (PASSAGE_HALF, south))] {
    let passage = plan.inside_wall(1, Axis::AlongX, side * PASSAGE_HALF, (hall_west, hall_east));

    // The innkeeper's own room is the last two bays of the south side made one.
    let own = side > 0.0 && count > 2;
    let rooms = if own { count - 1 } else { count };

    for at in 0..rooms {
      let from = hall_west + span * real(at);
      let to = if own && at + 1 == rooms {
        hall_east
      } else {
        from + span
      };

      if at > 0 {
        plan.inside_wall(1, Axis::AlongZ, from, ends);
      }

      plan.try_opening(Opening::door(
        WallRef::Partition(passage),
        1,
        from + span / 2.0 - DOOR_ASIDE,
        DoorSize::HOUSE,
      ));
      // Every chamber has its own window, in the middle of its outside wall.
      plan.try_opening(Opening::window(
        WallRef::Outer(if side > 0.0 {
          WallSide::South
        } else {
          WallSide::North
        }),
        1,
        f64::midpoint(from, to),
        true,
        at % 2 == 0,
      ));
      plan.room(
        1,
        (
          from + HALF_WALL,
          to - HALF_WALL,
          ends.0.min(ends.1) + if side > 0.0 { HALF_WALL } else { 0.0 },
          ends.0.max(ends.1) - if side > 0.0 { 0.0 } else { HALF_WALL },
        ),
        if own && at + 1 == rooms {
          RoomUse::Chamber
        } else {
          RoomUse::Bedroom
        },
      );
    }
  }
}
