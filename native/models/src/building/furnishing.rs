//! The furniture of a plan as it stands: where each piece blocks a walker.

use std::f64::consts::PI;

use crate::furniture::Standing;
use crate::math::Vec3;
use crate::model::Collider;
use crate::number::real;

use super::building_plan::BuildingPlan;
use super::placed::Placed;
use super::room::Room;
use super::stair::STAIR_WIDTH;
use super::stairwell::Stairwell;

/// The outline with which a placed piece blocks a walker, in the building's space, or
/// `None` for a piece that is walked over, hangs on a wall or stands on a table.
pub(super) fn floor_collider(plan: &BuildingPlan, placed: &Placed) -> Option<Collider> {
  let floor = plan.floor_level(placed.storey) + placed.lift;

  placed
    .piece
    .collider()
    .map(|collider| collider.placed(placed.turn, Vec3::new(placed.x, floor, placed.z)))
}

/// The area two spans along one line share, as a length in metres.
fn shared(a: (f64, f64), b: (f64, f64)) -> f64 {
  (a.1.min(b.1) - a.0.max(b.0)).max(0.0)
}

impl BuildingPlan {
  /// The floor a room has to stand things on, in square metres: its rectangle (for a
  /// round tower's room, the circle inside the wall) less the stairs that climb from it
  /// and the holes stairs come up through.
  #[must_use]
  pub fn room_floor(&self, room: &Room) -> f64 {
    if self.footprint.is_round() {
      let inside = self.storey_radius(room.storey) - self.wall_thickness;
      let ring = inside * inside - (inside - STAIR_WIDTH).max(0.0).powi(2);
      let flights: f64 = self
        .spiral_flights()
        .iter()
        .filter(|flight| flight.storey == room.storey)
        .map(|flight| flight.step_angle * real(flight.steps))
        .sum();
      let wells: f64 = self
        .stairwells()
        .iter()
        .map(|well| match *well {
          Stairwell::Sector { storey, from, to } if storey == room.storey => to - from,
          _ => 0.0,
        })
        .sum();

      return PI * inside * inside - (flights + wells) / 2.0 * ring;
    }

    let stairs: f64 = self
      .stairwells()
      .iter()
      .map(|well| match *well {
        Stairwell::Rect {
          storey,
          west,
          east,
          north,
          south,
        } if storey == room.storey || storey == room.storey + 1 => {
          shared((west, east), (room.west, room.east))
            * shared((north, south), (room.north, room.south))
        }
        _ => 0.0,
      })
      .sum();

    room.width() * room.depth() - stairs
  }

  /// The share of a room's floor that furniture stands on, 0–1: the outlines of every
  /// piece standing on the floor with its middle in the room, over
  /// [`BuildingPlan::room_floor`]. Rugs, things hung on walls and things stood on other
  /// things take up no floor.
  #[must_use]
  pub fn furnished_share(&self, room: &Room) -> f64 {
    let under: f64 = self
      .furniture
      .iter()
      .filter(|placed| placed.storey == room.storey && room.holds(placed.x, placed.z))
      .map(|placed| {
        let extent = placed.piece.extent();

        if extent.standing == Standing::Floor {
          extent.half_width * extent.half_depth * 4.0
        } else {
          0.0
        }
      })
      .sum();

    under / self.room_floor(room).max(f64::MIN_POSITIVE)
  }
}
