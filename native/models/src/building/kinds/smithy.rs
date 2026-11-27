//! A smithy.

use world::rng::Mulberry32;

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Fill, Opening, WallRef};
use super::super::partition::Axis;
use super::super::room::RoomUse;
use super::super::wall_side::WallSide;
use super::divide::HALF_WALL;

/// The least and greatest length of a smithy, in metres. A village smithy is a work
/// bay about 5 m square, for the forge, the anvil and a horse stood to be shod, with a
/// store at one end: 8 to 9.5 m in all.
const LENGTH: (f64, f64) = (8.0, 9.5);

/// Depth of a smithy over its walls, in metres.
const DEPTH: f64 = 6.0;

/// Height of the walls, floor to eaves, in metres: 3.0, headroom to swing a sledge.
const HEIGHT: f64 = 3.0;

/// Width of the store at one end, in metres from the end wall's inside face to the
/// middle of the wall that parts it from the work bay: racks of bar iron and a coal heap.
const STORE: f64 = 2.3;

/// Width and height of the open front of the work bay, in metres: wide enough to lead
/// a horse in, under a 2.4 m beam.
const OPEN_FRONT: (f64, f64) = (2.6, 2.4);

/// A smithy, varied by `seed` in its length, which end its store is at and whether the
/// work bay is open-fronted or shut by a double door. The forge hearth stands against
/// the back wall of the work bay under its chimney.
#[must_use]
pub(in super::super) fn smithy(seed: u32, style: &BuildingStyle) -> BuildingPlan {
  let mut rng = Mulberry32::new(seed);
  let length = LENGTH.0 + (LENGTH.1 - LENGTH.0) * rng.next_f64();
  let store_side = if rng.next_f64() < 0.5 { -1.0 } else { 1.0 };
  let open_fronted = rng.next_f64() < 0.5;
  let roof = style.roof_over(length, DEPTH);
  let mut plan = BuildingPlan::rect(
    BuildingKind::Smithy,
    (length, DEPTH),
    &[HEIGHT],
    style.house_wall(),
    style,
    roof,
    true,
  );
  let (west, east, north, south) = plan.interior(0);
  let wall_x = store_side * (east - STORE);
  // The work bay's two edges and the store's, west first.
  let (bay, store) = if store_side > 0.0 {
    ((west, wall_x - HALF_WALL), (wall_x + HALF_WALL, east))
  } else {
    ((wall_x + HALF_WALL, east), (west, wall_x - HALF_WALL))
  };
  let bay_x = f64::midpoint(bay.0, bay.1);
  let front = WallRef::Outer(WallSide::South);

  plan.chimney_on(WallSide::North, bay_x);

  let door = Opening::door(front, 0, bay_x, DoorSize::HALL);

  plan.try_opening(if open_fronted {
    Opening {
      width: OPEN_FRONT.0,
      height: OPEN_FRONT.1,
      fill: Fill::Open,
      ..door
    }
  } else {
    door
  });

  let wall = plan.inside_wall(0, Axis::AlongZ, wall_x, (north, south));

  plan.try_opening(Opening::door(
    WallRef::Partition(wall),
    0,
    south - 1.2,
    DoorSize::HOUSE,
  ));
  plan.room(0, (bay.0, bay.1, north, south), RoomUse::Forge);
  plan.room(0, (store.0, store.1, north, south), RoomUse::Store);

  for side in WallSide::ALL {
    plan.house_windows(side, 0);
  }

  plan
}
