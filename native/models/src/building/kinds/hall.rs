//! Halls: what sets one apart from another, and the plain ones of one room (a town's
//! common hall, a shed). The others are drawn up from the same spec in their own files.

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

impl HallSpec {
  /// The bare walls of the hall, built the way `style` builds, with storeys of the
  /// heights given.
  pub(in super::super) fn walls(&self, style: &BuildingStyle, storeys: &[f64]) -> BuildingPlan {
    let roof = style.roof_over(self.size.0, self.size.1);

    BuildingPlan::rect(
      self.kind,
      self.size,
      storeys,
      self.wall,
      style,
      roof,
      self.flagged,
    )
  }

  /// A row of the hall's windows down every wall of the ground floor that has room for
  /// them, but for a blind back.
  pub(in super::super) fn windows(&self, plan: &mut BuildingPlan) {
    let (width, height, sill) = self.window;

    for side in WallSide::ALL {
      if self.blind_back && side == WallSide::North {
        continue;
      }

      plan.window_row(side, 0, |along, _| {
        Opening::tall_window(WallRef::Outer(side), 0, along, (width, height), sill)
      });
    }
  }
}

/// A hall of one room, drawn up from its spec: the door in the middle of the front, a
/// row of windows down every wall that has room for them.
#[must_use]
pub(in super::super) fn hall(spec: &HallSpec, style: &BuildingStyle) -> BuildingPlan {
  let mut plan = spec.walls(style, &[spec.height]);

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
  spec.windows(&mut plan);
  plan
}
