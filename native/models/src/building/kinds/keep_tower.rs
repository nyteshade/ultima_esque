//! The square stone tower at the heart of a keep.

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Opening, WallRef};
use super::super::roof::{Roof, RoofForm};
use super::super::room::RoomUse;
use super::super::wall_side::WallSide;
use super::town_house::side_stair;

/// Side of the tower over its walls, in metres. A small Norman keep is 12 to 15 m
/// square (Goodrich's is 9, Rochester's 21). The browser version's keep, in
/// `renderer/models/landmarks/keep.js`, was a hall 4.4 by 4.2 m and 8.8 m tall inside a
/// wall 6.8 m square: a model of a keep, a third of the size of a small real one.
const SIDE: f64 = 12.0;

/// Thickness of the walls, in metres: 1.8, at the thin end for a keep (2 to 4 m), which
/// still leaves a room 8.4 m across.
const WALL: f64 = 1.8;

/// Height of each storey, floor to floor, in metres: a 4 m store under a guard room and
/// the lord's chamber, 3.6 m each.
const STOREYS: [f64; 3] = [4.0, 3.6, 3.6];

/// Where the arrow slits are along each wall, in metres from its middle.
const SLITS: [f64; 2] = [-2.4, 2.4];

/// A keep's tower: three storeys of one room each inside walls 1.8 m thick, arrow slits
/// on every side, battlements round a flat roof, a stair against the west wall from
/// each floor to the next.
#[must_use]
pub(in super::super) fn keep_tower(style: &BuildingStyle) -> BuildingPlan {
  let roof = Roof {
    form: RoofForm::Battlements,
    cover: style.cover,
  };
  let mut plan = BuildingPlan::rect(
    BuildingKind::KeepTower,
    (SIDE, SIDE),
    &STOREYS,
    WALL,
    style,
    roof,
    true,
  );

  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::South),
    0,
    0.0,
    DoorSize::HALL,
  ));

  for storey in 0..STOREYS.len() - 1 {
    plan.stairs.push(side_stair(&plan, storey));
  }

  plan.whole_storey(0, RoomUse::Store);
  plan.whole_storey(1, RoomUse::GuardRoom);
  plan.whole_storey(2, RoomUse::Chamber);

  for storey in 0..STOREYS.len() {
    for side in WallSide::ALL {
      for along in SLITS {
        plan.try_opening(Opening::slit(WallRef::Outer(side), storey, along));
      }
    }
  }

  plan
}
