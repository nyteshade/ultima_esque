//! A lighthouse.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::mesh::Surface;
use crate::number::real;

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Opening, WallRef};
use super::super::roof::{Roof, RoofForm};
use super::super::room::RoomUse;
use super::super::stair::Stair;
use super::wall_tower::STAIR_START;

/// Outside radius of the tower at the ground and at the lamp room, in metres. A harbour
/// light of the smaller kind is 6 to 8 m across at the foot and its lamp room 4 to 5. The browser version's, in
/// `renderer/models/lighthouse.js`, was 4.4 m across with its lamp at 13.2 m.
const RADII: (f64, f64) = (3.6, 2.9);

/// Thickness of the wall, in metres.
const WALL: f64 = 0.7;

/// Height of each storey, floor to floor, in metres: five floors of stair and store and
/// the lamp room on top, 18.8 m in all. Harbour lights stand 15 to 25 m.
const STOREYS: [f64; 6] = [3.4, 3.2, 3.2, 3.2, 3.0, 2.8];

/// Pitch of the lamp room's cap, in degrees: a low metal cone, as the browser version's.
const CAP_PITCH: f64 = 40.0;

/// How many panes the lamp room has round it.
const PANES: usize = 8;

/// Width and height of a lamp room pane and the height of its sill, in metres: glass
/// from knee to above head, so the lamp shows all round.
const PANE: (f64, f64, f64) = (0.8, 1.7, 0.6);

/// Angles of the small windows on the stair floors, in radians from the front,
/// alternating sides floor by floor.
const WINDOWS: [f64; 2] = [FRAC_PI_2, -FRAC_PI_2];

/// A lighthouse: five round floors (the oil store, the keeper's room, his bedchamber, a
/// workroom and the watch room) with a stair of stone treads winding up the inside
/// of the wall, and a lamp room glazed all round on top, under a metal cap.
#[must_use]
pub(in super::super) fn lighthouse(style: &BuildingStyle) -> BuildingPlan {
  let roof = Roof {
    form: RoofForm::Cone {
      pitch_degrees: CAP_PITCH,
    },
    cover: Surface::Metal,
  };
  let mut plan = BuildingPlan::round(BuildingKind::Lighthouse, RADII, &STOREYS, WALL, style, roof);
  let top = STOREYS.len() - 1;

  plan.try_opening(Opening::door(WallRef::Round, 0, 0.0, DoorSize::HOUSE));
  plan.stairs.push(Stair::Spiral { start: STAIR_START });

  for storey in 0..top {
    plan.whole_storey(
      storey,
      match storey {
        0 => RoomUse::Store,
        1 => RoomUse::Living,
        2 => RoomUse::Bedroom,
        3 => RoomUse::Workroom,
        _ => RoomUse::TowerFloor,
      },
    );
    plan.try_opening(Opening::window(
      WallRef::Round,
      storey,
      WINDOWS[storey % 2],
      false,
      false,
    ));
  }

  plan.whole_storey(top, RoomUse::LampRoom);

  for pane in 0..PANES {
    let angle = TAU * (real(pane) + 0.5) / real(PANES);

    plan.try_opening(Opening::tall_window(
      WallRef::Round,
      top,
      angle,
      (PANE.0, PANE.1),
      PANE.2,
    ));
  }

  plan
}
