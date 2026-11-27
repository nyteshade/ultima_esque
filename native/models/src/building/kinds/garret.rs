//! A garret: the top storey of a house, half in its roof.

use super::super::building_plan::BuildingPlan;
use super::super::opening::{Fill, Opening, WallRef, WindowFill};
use super::super::roof::{RidgeAxis, Roof, RoofForm};
use super::super::room::RoomUse;
use super::super::wall_side::WallSide;

/// Height of a garret's side walls under a pitched roof, floor to eaves, in metres:
/// 1.5, so that under a slope of 40 degrees or more a 1.75 m person stands upright from
/// 0.3 m inside the wall, and the eaves stand most of a storey lower than a full storey
/// would put them, as a house of "two storeys and a garret" shows from the street.
const GARRET_WALL: f64 = 1.5;

/// Height of the top storey where the roof is flat, in metres: there is no roof space
/// to stand up into, so it is the lowest full storey built here.
const FLAT_TOP_STOREY: f64 = 2.4;

/// Width, height and sill of a garret's window, in metres: a small light low in the
/// gable, its head under the eaves' plate.
const GARRET_WINDOW: (f64, f64, f64) = (0.6, 0.9, 0.4);

/// The height a garret's walls are built to under `roof`.
pub(in super::super) fn garret_wall(roof: &Roof) -> f64 {
  match roof.form {
    RoofForm::Gable { .. } => GARRET_WALL,
    _ => FLAT_TOP_STOREY,
  }
}

impl BuildingPlan {
  /// Makes `storey` a garret of `purpose`: one room the size of the house, with a small
  /// window in each gable (in the front and the back, where there are no gables).
  pub(in super::super) fn garret(&mut self, storey: usize, purpose: RoomUse) {
    let walls = match self.roof.form {
      RoofForm::Gable {
        ridge: RidgeAxis::AlongX,
        ..
      } => [WallSide::East, WallSide::West],
      _ => [WallSide::South, WallSide::North],
    };

    self.whole_storey(storey, purpose);

    for side in walls {
      self.try_opening(Opening {
        wall: WallRef::Outer(side),
        storey,
        along: 0.0,
        sill: GARRET_WINDOW.2,
        width: GARRET_WINDOW.0,
        height: GARRET_WINDOW.1,
        fill: Fill::Window(WindowFill {
          glazed: true,
          shutters: false,
          lit: false,
        }),
      });
    }
  }
}
