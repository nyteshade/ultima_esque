//! The round floors of a tower.

use std::f64::consts::PI;

use crate::furniture::{Piece, Standing};
use crate::number::real;

use super::super::building_kind::BuildingKind;
use super::super::furnisher::Furnisher;
use super::super::room::{Room, RoomUse};
use super::super::stairwell::Stairwell;
use super::palette::BLANKETS;
use super::pieces::{
  bed, grain_bin, packing_crate, small_box, tool_rack, washstand, weapon_rack, work_table,
};

/// The gap left between a tower's wall and the back corners of anything stood against
/// it, in metres: a finger, so nothing is built into the stone.
const WALL_GAP: f64 = 0.03;

/// How far round the wall a piece is moved on between tries, in radians, when it does
/// not fit where it was first put.
const ROUND_SHIFT: f64 = 0.12;

/// The greatest half size of a piece stood out on a tower's floor, in metres: a barrel,
/// a sack, a crate.
const INNER_PIECE: f64 = 0.46;

/// How far out from the middle the pieces on the floor stand, as a share of the inside
/// radius.
const INNER_REACH: f64 = 0.42;

/// How many places there are for pieces out on the floor.
const INNER_PLACES: usize = 3;

/// The angle between one place out on the floor and the next, in radians.
const INNER_SPREAD: f64 = 0.8;

/// How far from the middle of the floor a brazier stands, in metres: clear of the
/// stair's central post.
const BRAZIER_OUT: f64 = 0.9;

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

    f64::midpoint(taken.0, taken.1) + PI
  }

  /// Stands a piece with its back to a tower's wall at `angle` from the front, facing
  /// the middle of the floor, its two back corners a finger off the stone.
  fn against_round(&mut self, piece: Piece, room: &Room, angle: f64) -> bool {
    let extent = piece.extent();
    let inside = self.plan.storey_radius(room.storey) - self.plan.wall_thickness - WALL_GAP;
    let reach = (inside * inside - extent.half_width * extent.half_width)
      .max(0.0)
      .sqrt()
      - extent.half_depth;

    self.stand(
      piece,
      room.storey,
      reach * angle.sin(),
      reach * angle.cos(),
      angle + PI,
    )
  }

  /// Stands `pieces` round a tower's wall, each as near the side clear of the stair as
  /// it fits, until the floor is as full as such floors are.
  fn ring(&mut self, room: &Room, pieces: &[Piece]) {
    let clear = self.clear_side(room.storey);
    let tries = crate::number::whole(PI / ROUND_SHIFT);

    for &piece in pieces {
      if piece.extent().standing == Standing::Floor && self.full(room) {
        break;
      }

      for at in 0..tries * 2 {
        let side = if at % 2 == 0 { 1.0 } else { -1.0 };
        let angle = clear + side * ROUND_SHIFT * real(at.div_ceil(2));

        if self.against_round(piece, room, angle) {
          break;
        }
      }
    }

    // What the wall has no room for stands out on the floor, on the clear side, between
    // the wall's ring and the middle.
    let inside = self.plan.storey_radius(room.storey) - self.plan.wall_thickness;

    for (at, &piece) in pieces.iter().enumerate() {
      let extent = piece.extent();
      let small = extent.half_width.max(extent.half_depth) <= INNER_PIECE;

      if !small || extent.standing != Standing::Floor || self.full(room) {
        continue;
      }

      let angle = clear + (real(at % INNER_PLACES) - real(INNER_PLACES - 1) / 2.0) * INNER_SPREAD;
      let reach = inside * INNER_REACH;

      self.stand(
        piece,
        room.storey,
        reach * angle.sin(),
        reach * angle.cos(),
        angle + PI,
      );
    }
  }

  /// A round floor of a tower, furnished for its use: whatever it holds stands round
  /// the wall on the side clear of the stair.
  pub(super) fn round_room(&mut self, room: &Room) {
    let blanket = self.pick(&BLANKETS, BLANKETS[0]);
    let clear = self.clear_side(room.storey);
    let on_a_wall = self.plan.kind == BuildingKind::WallTower;
    let pieces = match room.purpose {
      RoomUse::Store => vec![
        Piece::Barrel,
        Piece::Sack,
        Piece::Barrel,
        packing_crate(),
        Piece::Sack,
        Piece::Barrel,
        small_box(),
        Piece::Sack,
        Piece::Barrel,
        packing_crate(),
      ],
      RoomUse::GuardRoom => vec![
        Piece::BunkBed { blanket },
        weapon_rack(),
        Piece::Chest,
        Piece::Bench { width: 1.2 },
        small_box(),
        Piece::Stool,
        Piece::Barrel,
      ],
      RoomUse::Living => vec![
        work_table(),
        Piece::Chest,
        Piece::Shelves,
        Piece::Stool,
        Piece::Barrel,
        small_box(),
      ],
      RoomUse::Bedroom => vec![
        bed(blanket),
        Piece::Chest,
        washstand(),
        Piece::Stool,
        small_box(),
      ],
      RoomUse::Workroom => vec![
        work_table(),
        tool_rack(),
        packing_crate(),
        Piece::Barrel,
        small_box(),
        Piece::Stool,
      ],
      RoomUse::MillRoom => vec![
        Piece::Millstones,
        Piece::SackStack,
        Piece::Sack,
        grain_bin(),
        Piece::Sack,
      ],
      RoomUse::Granary => vec![
        grain_bin(),
        Piece::SackStack,
        grain_bin(),
        Piece::Sack,
        Piece::SackStack,
        Piece::Sack,
      ],
      RoomUse::LampRoom => {
        self.stand(Piece::Lantern, room.storey, 0.0, 0.0, 0.0);

        vec![small_box()]
      }
      _ if on_a_wall => vec![weapon_rack(), packing_crate(), Piece::Barrel, small_box()],
      _ if self.plan.kind == BuildingKind::Windmill => {
        // The dust floor under the cap: the sack hoist's windlass.
        vec![Piece::Windlass, Piece::Sack, small_box()]
      }
      _ => vec![
        packing_crate(),
        Piece::Sack,
        Piece::Barrel,
        small_box(),
        Piece::Sack,
      ],
    };

    if matches!(room.purpose, RoomUse::GuardRoom | RoomUse::Living) || on_a_wall {
      self.stand(
        Piece::Brazier,
        room.storey,
        BRAZIER_OUT * clear.sin(),
        BRAZIER_OUT * clear.cos(),
        0.0,
      );
    }

    self.ring(room, &pieces);

    for aside in [-1.0, 1.0] {
      self.against_round(Piece::Sconce { lit: aside > 0.0 }, room, clear + aside);
    }
  }
}
