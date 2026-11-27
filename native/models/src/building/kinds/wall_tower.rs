//! A round tower on a curtain wall.

use std::f64::consts::{FRAC_PI_2, PI};

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Opening, WallRef};
use super::super::roof::{Roof, RoofForm, SPIRE_PITCH};
use super::super::room::RoomUse;
use super::super::stair::Stair;

/// Outside radius of the tower, in metres: a mural tower of a 13th-century castle is 6
/// to 9 m across. The browser version's, in `renderer/models/landmarks/parts.js`, had a
/// radius of 1 m on a keep and 2.6 m on a citadel.
const RADIUS: f64 = 3.6;

/// Thickness of the wall, in metres.
const WALL: f64 = 1.0;

/// Height of each storey, floor to floor, in metres.
const STOREYS: [f64; 3] = [3.4, 3.2, 3.2];

/// Angle the stair starts at, in radians from the door: far enough round that its foot
/// is clear of the doorway.
pub(in super::super) const STAIR_START: f64 = 0.75;

/// Angles of the arrow slits on each storey, in radians from the front: the three
/// quarters that look away from the door.
const SLITS: [f64; 3] = [FRAC_PI_2, PI, -FRAC_PI_2];

/// A wall tower: three round rooms one above another, a stair of stone treads winding
/// up inside the wall, arrow slits looking out, a low door at the foot. `capped` gives
/// it a pointed cap; otherwise it has battlements.
#[must_use]
pub(in super::super) fn wall_tower(capped: bool, style: &BuildingStyle) -> BuildingPlan {
  let form = if capped {
    RoofForm::Cone {
      pitch_degrees: SPIRE_PITCH,
    }
  } else {
    RoofForm::Battlements
  };
  let roof = Roof {
    form,
    cover: style.cover,
  };
  let mut plan = BuildingPlan::round(
    BuildingKind::WallTower,
    (RADIUS, RADIUS),
    &STOREYS,
    WALL,
    style,
    roof,
  );

  plan.try_opening(Opening::door(WallRef::Round, 0, 0.0, DoorSize::LOW));
  plan.stairs.push(Stair::Spiral { start: STAIR_START });

  for storey in 0..STOREYS.len() {
    plan.whole_storey(
      storey,
      match storey {
        0 => RoomUse::GuardRoom,
        1 => RoomUse::Store,
        _ => RoomUse::TowerFloor,
      },
    );

    for angle in SLITS {
      plan.try_opening(Opening::slit(WallRef::Round, storey, angle));
    }
  }

  plan
}
