//! The steps every kind of building is drawn up with: bare walls, then openings tried
//! one at a time, then rooms.

use crate::mesh::Surface;
use crate::number::{real, whole};

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::chimney::{CHIMNEY_ABOVE_RIDGE, CHIMNEY_IN_ROOM, CHIMNEY_SIDE, Chimney};
use super::super::footprint::Footprint;
use super::super::materials::Materials;
use super::super::opening::{Fill, Opening, WallRef};
use super::super::partition::{Axis, PARTITION_THICKNESS};
use super::super::plan_fault::PlanFault;
use super::super::roof::{Roof, RoofForm};
use super::super::room::{Room, RoomUse};
use super::super::wall_side::WallSide;

/// The least length of wall a window is given, in metres, and the wall left over at the
/// ends of a row. Same values as `(length - 1.4) / 2.7` in
/// `renderer/interiors/yard/building.js`.
const WINDOW_BAY: (f64, f64) = (2.7, 1.4);

/// Width a hearth is built to, in metres: 1.8, a cooking hearth a pot crane swings in.
pub(in super::super) const HEARTH_WIDTH: f64 = 1.8;

/// How near a hearth's middle a window's middle may be on the same wall, in metres:
/// half the hearth, half the window and a pier between.
const HEARTH_CLEAR: f64 = HEARTH_WIDTH / 2.0 + 0.45 + 0.3;

/// How far into the room from the wall's inside face a hearth and its stack reach, in
/// metres: the hearth's 0.9 m depth and a little.
const HEARTH_REACH: f64 = 1.0;

/// How far above a flat roof a chimney rises, in metres: head height, so smoke clears
/// anyone on the roof.
const CHIMNEY_ABOVE_FLAT: f64 = 1.8;

/// Of every ten windows, how many have a lamp behind them after dark. Same value as the
/// `% 10 < 6` in building.js.
const LIT_IN_TEN: usize = 6;

impl BuildingPlan {
  /// The bare walls of a rectangular building: no openings, rooms or furniture yet.
  pub(in super::super) fn rect(
    kind: BuildingKind,
    size: (f64, f64),
    storeys: &[f64],
    wall_thickness: f64,
    style: &BuildingStyle,
    roof: Roof,
    flagged: bool,
  ) -> Self {
    Self {
      kind,
      footprint: Footprint::Rect {
        width: size.0,
        depth: size.1,
      },
      storeys: storeys.to_vec(),
      wall_thickness,
      roof,
      openings: Vec::new(),
      partitions: Vec::new(),
      stairs: Vec::new(),
      chimney: None,
      materials: Materials::new(style.build, style.wall, style.roof, roof.cover, flagged),
      rooms: Vec::new(),
      furniture: Vec::new(),
    }
  }

  /// The bare wall of a round tower, `radii.0` at the ground and `radii.1` at the top.
  pub(in super::super) fn round(
    kind: BuildingKind,
    radii: (f64, f64),
    storeys: &[f64],
    wall_thickness: f64,
    style: &BuildingStyle,
    roof: Roof,
  ) -> Self {
    Self {
      footprint: Footprint::Round {
        radius: radii.0,
        top_radius: radii.1,
      },
      ..Self::rect(kind, (0.0, 0.0), storeys, wall_thickness, style, roof, true)
    }
  }

  /// Cuts an opening if the plan allows it there: inside its wall, clear of every other
  /// opening, not behind the hearth and not across the end of an inside wall. Returns
  /// whether it was cut.
  pub(in super::super) fn try_opening(&mut self, opening: Opening) -> bool {
    let at = self.openings.len();
    let (from, to) = opening.span();
    let is_window = matches!(opening.fill, Fill::Window(_));
    // A window is behind the hearth when the chimney stands against the same wall
    // within the hearth's width of it.
    let behind_hearth = self.chimney.is_some_and(|chimney| {
      self.opening_frame(&opening).is_some_and(|frame| {
        let from = crate::math::Vec3::new(chimney.x, frame.origin.y, chimney.z) - frame.origin;

        from.dot(frame.x).abs() < HEARTH_CLEAR
          && from.dot(frame.z).abs() < HEARTH_REACH + self.wall_thickness
      })
    });
    let across_a_wall = self.partitions.iter().any(|partition| {
      let meets = match (opening.wall, partition.axis) {
        (WallRef::Outer(side), Axis::AlongZ) => side.runs_along_x(),
        (WallRef::Outer(side), Axis::AlongX) => !side.runs_along_x(),
        _ => false,
      };

      meets
        && partition.storey == opening.storey
        && partition.at > from - PARTITION_THICKNESS
        && partition.at < to + PARTITION_THICKNESS
    });

    if is_window && (behind_hearth || across_a_wall) {
      return false;
    }

    self.openings.push(opening);

    let mut faults = Vec::new();

    self.opening_faults(&mut faults);

    let wrong = faults.iter().any(|fault| match *fault {
      PlanFault::NoSuchWall { opening }
      | PlanFault::PastWallEnd { opening }
      | PlanFault::TooTall { opening }
      | PlanFault::DoorDoesNotFit { opening } => opening == at,
      PlanFault::Overlap { first, second } => first == at || second == at,
      _ => false,
    });

    if wrong {
      self.openings.pop();
    }

    !wrong
  }

  /// A row of windows along one outside wall of one storey, as many as the wall has
  /// bays for, each made by `window` from its place along the wall and whether a lamp
  /// burns behind it. Those that would clash with a door, the hearth or an inside wall
  /// are left out.
  pub(in super::super) fn window_row(
    &mut self,
    side: WallSide,
    storey: usize,
    window: impl Fn(f64, bool) -> Opening,
  ) {
    let Footprint::Rect { width, depth } = self.footprint else {
      return;
    };
    let length = if side.runs_along_x() { width } else { depth };
    let count = whole((length - WINDOW_BAY.1) / WINDOW_BAY.0).max(1);

    for at in 0..count {
      let along = (real(at) + 0.5) / real(count) * length - length / 2.0;
      // Which windows are lit follows the pattern of building.js, from the window's
      // place in its row and its storey.
      let lit = (at * 7 + storey * 3 + side as usize) % 10 < LIT_IN_TEN;

      self.try_opening(window(along, lit));
    }
  }

  /// A house window in every bay of one wall of one storey.
  pub(in super::super) fn house_windows(&mut self, side: WallSide, storey: usize) {
    let shutters = self.materials.wall.surface != Surface::Wood;

    self.window_row(side, storey, |along, lit| {
      Opening::window(WallRef::Outer(side), storey, along, shutters, lit)
    });
  }

  /// Makes the whole of a storey one room.
  pub(in super::super) fn whole_storey(&mut self, storey: usize, purpose: RoomUse) {
    let (west, east, north, south) = self.interior(storey);

    self.rooms.push(Room {
      storey,
      west,
      east,
      north,
      south,
      purpose,
    });
  }

  /// Builds a chimney against the inside of an outside wall, its hearth's middle at
  /// `along` on that wall. The stack tops out above the ridge, or above head height on
  /// a flat roof.
  pub(in super::super) fn chimney_on(&mut self, side: WallSide, along: f64) {
    let Footprint::Rect { width, depth } = self.footprint else {
      return;
    };
    // The stack's front stands a hearth breast's depth into the room; the rest of it is
    // in the wall's thickness, as a gable chimney's is.
    let reach = if side.runs_along_x() { depth } else { width } / 2.0
      - self.wall_thickness
      - (CHIMNEY_IN_ROOM - CHIMNEY_SIDE / 2.0);
    let middle = side.outward() * reach;

    self.chimney = Some(Chimney {
      x: if side.runs_along_x() { along } else { middle.x },
      z: if side.runs_along_x() { middle.z } else { along },
      side: CHIMNEY_SIDE,
      top: self.stack_top(),
    });
  }

  /// The height a chimney's stack tops out at: above the ridge, or above head height on
  /// a roof that has none.
  pub(in super::super) fn stack_top(&self) -> f64 {
    match self.roof.form {
      RoofForm::Gable { .. } => self.ridge_height() + CHIMNEY_ABOVE_RIDGE,
      _ => self.eaves() + CHIMNEY_ABOVE_FLAT,
    }
  }
}
