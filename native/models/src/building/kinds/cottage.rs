//! A cottage: the one-room house of a village family.

use world::rng::Mulberry32;

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Opening, WallRef};
use super::super::partition::{Axis, Partition};
use super::super::roof::RoofForm;
use super::super::room::{Room, RoomUse};
use super::super::stair::Stair;
use super::super::wall_side::WallSide;

/// The least and greatest length of a cottage, in metres, over its walls. A
/// two-bay English cottage is 8 to 10 m long. (The browser version's houses, in
/// `renderer/interiors/rooms/village-green.js`, are 7.5 to 10.)
const LENGTH: (f64, f64) = (8.0, 10.0);

/// The least and greatest depth of a cottage, in metres: one span of roof timber, 16 to
/// 20 feet over the walls. (village-green.js: 6.5 to 7.5.)
const DEPTH: (f64, f64) = (5.6, 6.6);

/// Height of the walls, floor to eaves, in metres: 2.5, low under a steep thatch, with
/// room for a 2 m door and its lintel.
const STOREY: f64 = 2.5;

/// Height of the loft's side walls, floor to eaves, in metres: 0.9, a knee wall, so
/// that under thatch at 50 degrees a 1.75 m person stands upright from 0.7 m inside the
/// wall and the eaves stay within reach of a short ladder (3.55 m).
const LOFT_WALL: f64 = 0.9;

/// How far from the end of the room the loft ladder's foot stands, in metres: a
/// landing, a walker's radius and a hand's breadth behind it.
const LADDER_FROM_END: f64 = 1.3;

/// A cottage longer than this has its far end walled off as a bedchamber, in metres.
const ROOMY_FROM: f64 = 9.0;

/// Width of the bedchamber, in metres: a bed's length and room to pass its foot.
const CHAMBER_WIDTH: f64 = 2.7;

/// How far from the middle of the front the door may be, as a share of the length.
const DOOR_WANDER: f64 = 0.12;

/// A cottage, varied by `seed`: its length and depth, which gable the hearth is at and
/// where the door is. One storey, and under a pitched roof a loft over it reached by a
/// ladder; the longer ones have a bedchamber walled off at the end away from the hearth.
#[must_use]
pub(in super::super) fn cottage(seed: u32, style: &BuildingStyle) -> BuildingPlan {
  let mut rng = Mulberry32::new(seed);
  let width = LENGTH.0 + (LENGTH.1 - LENGTH.0) * rng.next_f64();
  let depth = DEPTH.0 + (DEPTH.1 - DEPTH.0) * rng.next_f64();
  let hearth_side = if rng.next_f64() < 0.5 {
    WallSide::East
  } else {
    WallSide::West
  };
  let away = -hearth_side.outward().x;
  let roof = style.roof_over(width, depth);
  // Under a pitched roof the cottage has a loft; under a flat one there is no roof
  // space to make one in.
  let lofted = matches!(roof.form, RoofForm::Gable { .. });
  let storeys: &[f64] = if lofted {
    &[STOREY, LOFT_WALL]
  } else {
    &[STOREY]
  };
  let mut plan = BuildingPlan::rect(
    BuildingKind::Cottage,
    (width, depth),
    storeys,
    style.house_wall(),
    style,
    roof,
    false,
  );
  let (west, east, north, south) = plan.interior(0);
  let door_x = (rng.next_f64() - 0.5) * 2.0 * DOOR_WANDER * width + away * -0.5;

  plan.chimney_on(hearth_side, 0.0);
  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::South),
    0,
    door_x,
    DoorSize::HOUSE,
  ));

  if width >= ROOMY_FROM {
    // The chamber is at the end away from the hearth, behind an inside wall.
    let wall_x = away * (east - CHAMBER_WIDTH);
    let (chamber, living) = if away > 0.0 {
      ((wall_x, east), (west, wall_x))
    } else {
      ((west, wall_x), (wall_x, east))
    };

    plan.partitions.push(Partition {
      storey: 0,
      axis: Axis::AlongZ,
      at: wall_x,
      from: north,
      to: south,
    });
    plan.try_opening(Opening::door(
      WallRef::Partition(0),
      0,
      south - 1.4,
      DoorSize::HOUSE,
    ));
    plan.rooms.push(Room {
      storey: 0,
      west: living.0,
      east: living.1,
      north,
      south,
      purpose: RoomUse::Living,
    });
    plan.rooms.push(Room {
      storey: 0,
      west: chamber.0,
      east: chamber.1,
      north,
      south,
      purpose: RoomUse::Bedroom,
    });
  } else {
    plan.whole_storey(0, RoomUse::Living);
  }

  if lofted {
    // The ladder stands under the ridge at the end away from the hearth, clear of that
    // end's wall, and climbs toward the hearth.
    let end = if width >= ROOMY_FROM {
      east - CHAMBER_WIDTH
    } else {
      east
    };

    plan.stairs.push(Stair::Ladder {
      from_storey: 0,
      foot_x: away * (end - LADDER_FROM_END),
      foot_z: 0.0,
      toward: hearth_side,
    });
    plan.garret(1, RoomUse::Garret);
  }

  for side in WallSide::ALL {
    plan.house_windows(side, 0);
  }

  plan
}
