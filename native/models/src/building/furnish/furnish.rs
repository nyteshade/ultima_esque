//! Furnishing every room of a plan.

use crate::furniture::Piece;

use super::super::building_plan::BuildingPlan;
use super::super::furnisher::Furnisher;
use super::super::kinds::HEARTH_WIDTH;
use super::super::partition::PARTITION_THICKNESS;
use super::super::room::{Room, RoomUse};
use super::super::wall_side::WallSide;

/// How far beyond a room's edge a chimney may stand and still have that room's hearth
/// built against it, in metres: on the middle line of the inside wall that bounds the
/// room, where two hearths stand back to back under one stack.
const BACK_TO_BACK: f64 = PARTITION_THICKNESS / 2.0 + 0.01;

/// The wall of a room a hearth is built against for a chimney at (`x`, `z`), and the
/// hearth's place along it: the nearest wall, for a chimney that stands in the room; the
/// wall the chimney stands on, for one on the room's edge; `None` for a chimney
/// elsewhere.
fn hearth_place(room: &Room, x: f64, z: f64) -> Option<(WallSide, f64)> {
  let (beside_x, beside_z) = (
    x > room.west && x < room.east,
    z > room.north && z < room.south,
  );
  let reach = if room.holds(x, z) {
    f64::INFINITY
  } else {
    BACK_TO_BACK
  };
  let walls = [
    ((z - room.north).abs(), WallSide::North, x, beside_x),
    ((room.south - z).abs(), WallSide::South, x, beside_x),
    ((x - room.west).abs(), WallSide::West, z, beside_z),
    ((room.east - x).abs(), WallSide::East, z, beside_z),
  ];

  walls
    .into_iter()
    .filter(|&(off, _, _, beside)| beside && off <= reach)
    .min_by(|a, b| a.0.total_cmp(&b.0))
    .map(|(_, wall, along, _)| (wall, along))
}

/// Furnishes every room of `plan` for what it is used as, with choices drawn from
/// `seed`. The hearth goes in first, under the chimney, since everything else is
/// arranged round it. Every piece is placed through [`Furnisher`], so the furnished plan
/// passes its own checks: nothing stands in a wall or a doorway and every floor can
/// still be walked.
pub(in super::super) fn furnish(plan: BuildingPlan, seed: u32) -> BuildingPlan {
  let mut furnisher = Furnisher::new(plan, seed);
  let rooms = furnisher.plan.rooms.clone();
  let round = furnisher.plan.footprint.is_round();

  for room in &rooms {
    let hearth = furnisher
      .plan
      .chimney
      .filter(|_| room.storey == 0)
      .and_then(|chimney| hearth_place(room, chimney.x, chimney.z));

    if let Some((wall, along)) = hearth {
      let height = furnisher.plan.headroom(room.storey);
      let piece = match room.purpose {
        RoomUse::Kitchen => Piece::CookingHearth {
          width: HEARTH_WIDTH,
          height,
        },
        RoomUse::Forge => Piece::Forge { height },
        _ => Piece::Hearth {
          width: HEARTH_WIDTH,
          height,
        },
      };

      furnisher.against(piece, room, wall, along);
    }

    if round {
      furnisher.round_room(room);

      continue;
    }

    match room.purpose {
      RoomUse::Living => furnisher.living(room, hearth),
      RoomUse::Kitchen => furnisher.kitchen(room, hearth),
      RoomUse::Bedroom => furnisher.bedroom(room),
      RoomUse::Chamber => furnisher.chamber(room),
      RoomUse::Garret => furnisher.garret(room),
      RoomUse::TapRoom => furnisher.tap_room(room, hearth),
      RoomUse::CommonHall => furnisher.common_hall(room, hearth),
      RoomUse::Dormitory => furnisher.dormitory(room, hearth),
      RoomUse::GuardRoom => furnisher.guard_room(room),
      RoomUse::WindlassRoom => furnisher.windlass_room(room),
      RoomUse::Shop => furnisher.shop(room),
      RoomUse::Workroom => furnisher.workroom(room),
      RoomUse::Store => furnisher.store(room),
      RoomUse::Buttery => furnisher.buttery(room),
      RoomUse::Pantry => furnisher.pantry(room),
      RoomUse::Granary => furnisher.granary(room),
      RoomUse::Nave => furnisher.nave(room),
      RoomUse::Sanctum => furnisher.sanctum(room),
      RoomUse::Vestry => furnisher.vestry(room),
      RoomUse::GreatHall => furnisher.great_hall(room, hearth),
      RoomUse::ThroneHall => furnisher.throne_hall(room),
      RoomUse::Antechamber => furnisher.antechamber(room),
      RoomUse::Corridor => furnisher.corridor(room),
      RoomUse::Stable => furnisher.stable(room),
      RoomUse::HayLoft => furnisher.hay_loft(room),
      RoomUse::Barn => furnisher.barn(room),
      RoomUse::Forge => furnisher.forge(room, hearth),
      RoomUse::MillRoom | RoomUse::TowerFloor | RoomUse::LampRoom => {
        furnisher.round_room(room);
      }
    }
  }

  furnisher.finish()
}
