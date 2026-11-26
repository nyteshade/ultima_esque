//! Halls of one great room: a town's common hall, a barracks, a chapel, a lord's great
//! hall, a throne hall. They differ in size, in their doors and windows and in how they
//! are furnished.

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::door::DoorSize;
use super::super::opening::{Opening, WallRef};
use super::super::room::RoomUse;
use super::super::wall_side::WallSide;

/// What sets one hall apart from another.
pub(in super::super) struct HallSpec {
  /// What the building is.
  pub(in super::super) kind: BuildingKind,
  /// What its one room is for.
  pub(in super::super) purpose: RoomUse,
  /// Length and depth over the walls, in metres.
  pub(in super::super) size: (f64, f64),
  /// Height of the walls, floor to eaves, in metres.
  pub(in super::super) height: f64,
  /// Thickness of the walls, in metres.
  pub(in super::super) wall: f64,
  /// The door in the middle of the front.
  pub(in super::super) door: DoorSize,
  /// Width and height of each window and the height of its sill, in metres.
  pub(in super::super) window: (f64, f64, f64),
  /// True for a hearth in the middle of the back wall.
  pub(in super::super) hearth: bool,
  /// True for a floor of stone flags rather than boards.
  pub(in super::super) flagged: bool,
  /// True for a back wall with no windows: the wall a throne or an altar's light is
  /// seen against, and banners hang on.
  pub(in super::super) blind_back: bool,
}

/// A town's common hall: 22 by 11 m, as it stands in the square in
/// `renderer/interiors/rooms/town.js` (whose room inside, `rooms/hall.js`, was only 14
/// by 10). Walls 5 m to the eaves, tall windows, a hearth on the back wall.
pub(in super::super) const COMMON_HALL: HallSpec = HallSpec {
  kind: BuildingKind::CommonHall,
  purpose: RoomUse::CommonHall,
  size: (22.0, 11.0),
  height: 5.0,
  wall: 0.6,
  door: DoorSize::HALL,
  window: (1.0, 2.4, 1.2),
  hearth: true,
  flagged: false,
  blind_back: false,
};

/// A barracks: 12 by 16 m, as in the bailey of `rooms/keep-yard.js` (the room inside,
/// `rooms/barracks.js`, was 15 by 10: wider than its own building). Walls 3.4 m.
pub(in super::super) const BARRACKS: HallSpec = HallSpec {
  kind: BuildingKind::Barracks,
  purpose: RoomUse::Dormitory,
  size: (12.0, 16.0),
  height: 3.4,
  wall: 0.6,
  door: DoorSize::HALL,
  window: (0.9, 1.2, 1.1),
  hearth: false,
  flagged: true,
  blind_back: false,
};

/// A chapel: 12 m square, as in the town square of `rooms/town.js` (the sanctum inside
/// was 11 m square, which only a wall half a metre thick allows: here it is 0.7 and the
/// room 10.6). Walls 6 m, lancet windows.
pub(in super::super) const CHAPEL: HallSpec = HallSpec {
  kind: BuildingKind::Chapel,
  purpose: RoomUse::Sanctum,
  size: (12.0, 12.0),
  height: 6.0,
  wall: 0.7,
  door: DoorSize::HALL,
  window: (0.8, 3.0, 1.6),
  hearth: false,
  flagged: true,
  blind_back: true,
};

/// A lord's great hall: 26 by 14 m, as in the bailey of `rooms/keep-yard.js` (the room
/// inside, `rooms/great-hall.js`, was 18 by 13). Walls 0.9 m thick and 7.5 m to the
/// eaves; a great hall of the 13th century is about this size.
pub(in super::super) const GREAT_HALL: HallSpec = HallSpec {
  kind: BuildingKind::GreatHall,
  purpose: RoomUse::GreatHall,
  size: (26.0, 14.0),
  height: 7.5,
  wall: 0.9,
  door: DoorSize::GREAT,
  window: (1.2, 3.6, 2.0),
  hearth: false,
  flagged: true,
  blind_back: true,
};

/// A throne hall: 38 by 20 m, as in the great court of `rooms/citadel-yard.js` (the
/// room inside, `rooms/throne-hall.js`, was 22 by 20). Walls 1.2 m thick and 9.5 m to
/// the eaves: Westminster Hall is 73 by 20.
pub(in super::super) const THRONE_HALL: HallSpec = HallSpec {
  kind: BuildingKind::ThroneHall,
  purpose: RoomUse::ThroneHall,
  size: (38.0, 20.0),
  height: 9.5,
  wall: 1.2,
  door: DoorSize::GREAT,
  window: (1.4, 4.5, 2.4),
  hearth: false,
  flagged: true,
  blind_back: true,
};

/// A stable: 12 m square, as in the bailey of `rooms/keep-yard.js`, with a door two
/// horses pass in.
pub(in super::super) const STABLE: HallSpec = HallSpec {
  kind: BuildingKind::Stable,
  purpose: RoomUse::Stable,
  size: (12.0, 12.0),
  height: 3.2,
  wall: 0.2,
  door: DoorSize::HALL,
  window: (0.9, 0.8, 1.5),
  hearth: false,
  flagged: true,
  blind_back: true,
};

/// A shed on a quay or in a yard: 5 by 4 m of boards, a store.
pub(in super::super) const SHED: HallSpec = HallSpec {
  kind: BuildingKind::Shed,
  purpose: RoomUse::Store,
  size: (5.0, 4.0),
  height: 2.5,
  wall: 0.2,
  door: DoorSize::HOUSE,
  window: (0.9, 0.8, 1.2),
  hearth: false,
  flagged: false,
  blind_back: false,
};

/// A hall of one room, drawn up from its spec: the door in the middle of the front, a
/// row of windows down every wall that has room for them.
#[must_use]
pub(in super::super) fn hall(spec: &HallSpec, style: &BuildingStyle) -> BuildingPlan {
  let roof = style.roof_over(spec.size.0, spec.size.1);
  let mut plan = BuildingPlan::rect(
    spec.kind,
    spec.size,
    &[spec.height],
    spec.wall,
    style,
    roof,
    spec.flagged,
  );
  let (width, height, sill) = spec.window;

  if spec.hearth {
    plan.chimney_on(WallSide::North, 0.0);
  }

  plan.try_opening(Opening::door(
    WallRef::Outer(WallSide::South),
    0,
    0.0,
    spec.door,
  ));
  plan.whole_storey(0, spec.purpose);

  for side in WallSide::ALL {
    if spec.blind_back && side == WallSide::North {
      continue;
    }

    plan.window_row(side, 0, |along, _| {
      Opening::tall_window(WallRef::Outer(side), 0, along, (width, height), sill)
    });
  }

  plan
}
