//! Furnishing every room of a plan.

use crate::furniture::Piece;

use super::super::building_plan::BuildingPlan;
use super::super::furnisher::Furnisher;
use super::super::kinds::HEARTH_WIDTH;
use super::super::room::{Room, RoomUse};
use super::super::wall_side::WallSide;

/// The wall of a room nearest a point inside it, and the point's place along that wall.
fn nearest_wall(room: &Room, x: f64, z: f64) -> (WallSide, f64) {
  let walls = [
    (z - room.north, WallSide::North, x),
    (room.south - z, WallSide::South, x),
    (x - room.west, WallSide::West, z),
    (room.east - x, WallSide::East, z),
  ];

  walls
    .into_iter()
    .min_by(|a, b| a.0.total_cmp(&b.0))
    .map_or((WallSide::North, x), |(_, wall, along)| (wall, along))
}

/// Furnishes every room of `plan` for what it is used as, with choices drawn from
/// `seed`. The hearth goes in first, under the chimney, since everything else is
/// arranged round it. Every piece is placed through [`Furnisher`], so the furnished plan
/// passes its own checks: nothing stands in a wall or a doorway and every floor can
/// still be walked.
pub(in super::super) fn furnish(plan: BuildingPlan, seed: u32) -> BuildingPlan {
  let mut furnisher = Furnisher::new(plan, seed);
  let rooms = furnisher.plan.rooms.clone();

  for room in &rooms {
    let hearth_wall = furnisher.plan.chimney.and_then(|chimney| {
      (room.storey == 0 && room.holds(chimney.x, chimney.z)).then(|| {
        let (wall, along) = nearest_wall(room, chimney.x, chimney.z);
        let hearth = Piece::Hearth {
          width: HEARTH_WIDTH,
          height: furnisher.plan.headroom(room.storey),
        };

        furnisher.against(hearth, room, wall, along);
        wall
      })
    });

    match room.purpose {
      RoomUse::Living => furnisher.living(room, hearth_wall),
      RoomUse::Bedroom => furnisher.bedroom(room),
      RoomUse::TapRoom => furnisher.tap_room(room),
      RoomUse::CommonHall => furnisher.common_hall(room),
      RoomUse::Dormitory => furnisher.dormitory(room),
      RoomUse::Shop => furnisher.shop(room),
      RoomUse::Store => furnisher.store(room),
      RoomUse::Sanctum => furnisher.sanctum(room),
      RoomUse::GreatHall => furnisher.great_hall(room, false),
      RoomUse::ThroneHall => furnisher.great_hall(room, true),
      RoomUse::MillRoom => furnisher.mill_room(room),
      RoomUse::TowerFloor => furnisher.tower_floor(room),
      RoomUse::LampRoom => furnisher.lamp_room(room),
      RoomUse::Stable => furnisher.stable(room),
      RoomUse::GuardRoom => furnisher.guard_room(room),
    }
  }

  furnisher.finish()
}
