//! A tower windmill.

use std::f64::consts::{FRAC_PI_2, PI};

use crate::mesh::Surface;

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Opening, WallRef};
use super::super::roof::{Roof, RoofForm};
use super::super::room::RoomUse;
use super::super::stair::Stair;
use super::wall_tower::STAIR_START;

/// Outside radius of the tower at the ground and at the top, in metres. A small English
/// tower mill is 6 to 7 m across at the base and tapers to about 5 under the cap. The browser
/// version's, in `renderer/models/windmill.js`, was 4.6 m across and 7 m tall with 5.6 m
/// sails: about two thirds of the size of a small real one.
const RADII: (f64, f64) = (3.4, 2.5);

/// Thickness of the wall, in metres: two feet of brick or stone.
const WALL: f64 = 0.6;

/// Height of each storey, floor to floor, in metres: the meal floor, the stone floor,
/// the bin floor and the dust floor under the cap. Together 10.8 m, so 8 m sails on a
/// shaft just above them clear the ground by a storey.
const STOREYS: [f64; 4] = [2.8, 2.7, 2.7, 2.6];

/// Pitch of the cap, in degrees: a boat-shaped boarded cap is about as steep as it is
/// wide.
const CAP_PITCH: f64 = 48.0;

/// Angles of the windows on each storey above the ground, in radians from the front.
const WINDOWS: [f64; 2] = [FRAC_PI_2, -FRAC_PI_2];

/// A tower mill: four round floors inside a tapering wall under a boarded cap, a door
/// front and back (so one is always clear of the turning sails), a stair of stone
/// treads up the inside of the wall, a window each side on every floor.
#[must_use]
pub(in super::super) fn windmill(style: &BuildingStyle) -> BuildingPlan {
  let roof = Roof {
    form: RoofForm::Cone {
      pitch_degrees: CAP_PITCH,
    },
    cover: Surface::Wood,
  };
  let mut plan = BuildingPlan::round(BuildingKind::Windmill, RADII, &STOREYS, WALL, style, roof);

  plan.try_opening(Opening::door(WallRef::Round, 0, 0.0, DoorSize::HOUSE));
  plan.try_opening(Opening::door(WallRef::Round, 0, PI, DoorSize::HOUSE));
  plan.stairs.push(Stair::Spiral { start: STAIR_START });

  for storey in 0..STOREYS.len() {
    plan.whole_storey(
      storey,
      match storey {
        0 => RoomUse::Store,
        1 => RoomUse::MillRoom,
        2 => RoomUse::Granary,
        _ => RoomUse::TowerFloor,
      },
    );

    for angle in WINDOWS {
      plan.try_opening(Opening::window(
        WallRef::Round,
        storey,
        angle,
        false,
        storey == 0,
      ));
    }
  }

  plan
}
