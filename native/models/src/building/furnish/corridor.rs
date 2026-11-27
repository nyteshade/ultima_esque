//! Passages, landings and stair halls.

use crate::furniture::Piece;

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;

/// How far apart the lights of a passage are, in metres of wall.
const LIGHTS: f64 = 6.0;

impl Furnisher {
  /// A passage or a stair hall: lights on the walls, and a chest or a bench where one
  /// stands without being in the way.
  pub(super) fn corridor(&mut self, room: &Room) {
    let piece = if self.chance(0.5) {
      Piece::Chest
    } else {
      Piece::Bench { width: 1.2 }
    };
    let first = self.pick(&WallSide::ALL, WallSide::North);

    if room.width().min(room.depth()) > WIDE_ENOUGH {
      self.round_walls(room, first, &[piece]);
    }

    if room.width().min(room.depth()) > WIDE_ENOUGH {
      let cloak = self.pick(&super::palette::BLANKETS, super::palette::BLANKETS[0]);

      self.must_have(
        room,
        first.opposite(),
        Piece::CoatPegs { width: 1.2, cloak },
      );
    }

    self.sconces(room, LIGHTS);
  }
}

/// The least width of a passage that has anything stood in it, in metres: a chest's
/// depth and a walker's way past it with room to spare.
const WIDE_ENOUGH: f64 = 1.9;
