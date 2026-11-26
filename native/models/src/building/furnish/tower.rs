//! The round floors of a tower: a store, a mill's stone floor, a lighthouse's lamp room.

use std::f64::consts::PI;

use crate::furniture::Piece;
use crate::number::real;

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::stairwell::Stairwell;

/// The gap left between a tower's wall and anything stood against it, in metres: the
/// curve of the wall keeps a square thing a finger off it.
const WALL_GAP: f64 = 0.05;

/// How far apart, as an angle in radians, things stood round a tower floor are.
const ROUND_SPACING: f64 = 0.55;

impl Furnisher {
  /// The direction, as an angle from the front, of the part of a tower floor farthest
  /// from its stairs: opposite the middle of the stretch the stair and its hole take up.
  fn clear_side(&self, storey: usize) -> f64 {
    let flights = self.plan.spiral_flights();
    let up = flights.iter().find(|flight| flight.storey == storey);
    let hole = self
      .plan
      .stairwells()
      .into_iter()
      .find_map(|well| match well {
        Stairwell::Sector {
          storey: holed,
          from,
          to,
        } if holed == storey => Some((from, to)),
        _ => None,
      });
    let taken = match (hole, up) {
      (Some((from, _)), Some(flight)) => {
        (from, flight.start + flight.step_angle * real(flight.steps))
      }
      (Some(hole), None) => hole,
      (None, Some(flight)) => (
        flight.start,
        flight.start + flight.step_angle * real(flight.steps),
      ),
      (None, None) => (PI, PI),
    };

    (taken.0 + taken.1) / 2.0 + PI
  }

  /// How far from the middle of a tower floor the middle of a piece stands when it is
  /// set against the wall: the inside radius less half the piece and a finger's gap.
  fn by_the_wall(&self, storey: usize, piece: Piece) -> f64 {
    let extent = piece.extent();

    self.plan.storey_radius(storey)
      - self.plan.wall_thickness
      - extent.half_width.max(extent.half_depth)
      - WALL_GAP
  }

  /// Stands a piece on a tower floor at `reach` metres from the middle, `aside` radians
  /// round from the clear side, facing the middle.
  fn stand_round(&mut self, piece: Piece, room: &Room, reach: f64, aside: f64) -> bool {
    let angle = self.clear_side(room.storey) + aside;

    self.stand(
      piece,
      room.storey,
      reach * angle.sin(),
      reach * angle.cos(),
      angle + PI,
    )
  }

  /// A store floor of a tower: sacks, a barrel and a crate against the wall on the side
  /// clear of the stair.
  pub(super) fn tower_floor(&mut self, room: &Room) {
    if self.plan.footprint.is_round() {
      for (at, piece) in [
        Piece::Sack,
        Piece::Barrel,
        Piece::Crate { side: 0.6 },
        Piece::Sack,
      ]
      .into_iter()
      .enumerate()
      {
        let aside = (real(at) - 1.5) * ROUND_SPACING;
        let reach = self.by_the_wall(room.storey, piece);

        self.stand_round(piece, room, reach, aside);
      }
    } else {
      // The passage of a gatehouse is kept clear but for a brazier by the stair's foot.
      let (middle_x, middle_z) = room.middle();

      self.stand(
        Piece::Brazier,
        room.storey,
        middle_x - room.width() / 4.0,
        middle_z + room.depth() / 3.0,
        0.0,
      );
    }
  }

  /// A mill's stone floor: the millstones in their casing against the wall on the side
  /// away from the stair (they stand off the middle, round the upright shaft's great
  /// wheel, in a tower mill), with sacks of grain waiting either side.
  pub(super) fn mill_room(&mut self, room: &Room) {
    let stones = self.by_the_wall(room.storey, Piece::Millstones);
    let sacks = self.by_the_wall(room.storey, Piece::Sack);

    self.stand_round(Piece::Millstones, room, stones, 0.0);

    for aside in [-2.0, 2.0] {
      self.stand_round(Piece::Sack, room, sacks, aside * ROUND_SPACING);
    }
  }

  /// A lighthouse's lamp room: the lamp on its pedestal in the middle of the floor.
  pub(super) fn lamp_room(&mut self, room: &Room) {
    self.stand(Piece::Lantern, room.storey, 0.0, 0.0, 0.0);
  }
}
