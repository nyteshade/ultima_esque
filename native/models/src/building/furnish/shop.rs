//! A shop's front room and a store room.

use crate::furniture::Piece;
use crate::number::{real, whole};

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;

/// Length of a shop's counter, in metres: most of the room's width, with a way round
/// one end.
const COUNTER: f64 = 2.8;

/// How far the counter stands from the back wall of the shop, in metres: room for the
/// shopkeeper and the shelves.
const BEHIND_COUNTER: f64 = 1.5;

/// Spacing of things stood in a row along a wall, in metres.
const ROW_SPACING: f64 = 0.95;

/// Side of a store's crates, in metres.
const CRATE: f64 = 0.7;

impl Furnisher {
  /// A shop: the counter across the room, shelves of goods on the wall behind it and on
  /// a side wall, a crate and a barrel.
  pub(super) fn shop(&mut self, room: &Room) {
    let (middle_x, middle_z) = room.middle();

    self.stand(
      Piece::Counter { width: COUNTER },
      room.storey,
      middle_x - 0.6,
      room.north + BEHIND_COUNTER,
      0.0,
    );
    self.first_fit(
      Piece::Shelves,
      room,
      &[
        (WallSide::North, middle_x - 1.2),
        (WallSide::North, middle_x),
      ],
    );
    self.first_fit(
      Piece::Shelves,
      room,
      &[
        (WallSide::West, middle_z + 0.6),
        (WallSide::East, middle_z + 0.6),
      ],
    );
    self.first_fit(
      Piece::Barrel,
      room,
      &[
        (WallSide::East, room.south - 0.9),
        (WallSide::West, room.south - 0.9),
      ],
    );
    self.first_fit(
      Piece::Crate { side: CRATE },
      room,
      &[
        (WallSide::East, middle_z),
        (WallSide::West, room.north + 0.6),
      ],
    );
    self.against(
      Piece::Sconce { lit: true },
      room,
      WallSide::West,
      room.north + 0.8,
    );
  }

  /// A store room: barrels along the back wall, crates and sacks along the sides,
  /// shelves where there is wall left.
  pub(super) fn store(&mut self, room: &Room) {
    let (middle_x, middle_z) = room.middle();
    let row = whole((room.width() - 1.0) / ROW_SPACING).clamp(1, 5);

    for at in 0..row {
      let x = room.west + 0.6 + real(at) * ROW_SPACING;

      self.against(Piece::Barrel, room, WallSide::North, x);
    }

    for (wall, piece) in [
      (WallSide::West, Piece::Crate { side: CRATE }),
      (WallSide::East, Piece::Sack),
    ] {
      for z in [middle_z - 0.5, middle_z + 0.4] {
        self.against(piece, room, wall, z);
      }
    }

    self.first_fit(
      Piece::Shelves,
      room,
      &[
        (WallSide::South, middle_x - 1.0),
        (WallSide::South, middle_x + 1.0),
        (WallSide::East, room.north + 1.0),
      ],
    );
  }
}
