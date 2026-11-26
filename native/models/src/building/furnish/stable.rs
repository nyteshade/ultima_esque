//! A stable.

use crate::furniture::Piece;
use crate::number::{real, whole};

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;

/// The wall each manger is given, in metres: a standing stall is 1.8 m wide and a
/// manger serves two.
const MANGER_BAY: f64 = 3.2;

/// How far from a corner a heap of hay lies, in metres: its own radius and a little.
const HAY_FROM_CORNER: f64 = 1.1;

impl Furnisher {
  /// A stable: mangers along the back wall, hay heaped in the front corners, a barrel
  /// of water and a crate of tack by the side walls.
  pub(super) fn stable(&mut self, room: &Room) {
    let (_, middle_z) = room.middle();
    let mangers = whole(room.width() / MANGER_BAY).max(1);

    for at in 0..mangers {
      let x = room.west + room.width() * (real(at) + 0.5) / real(mangers);

      self.against(Piece::Trough, room, WallSide::North, x);
    }

    self.stand(
      Piece::HayPile,
      room.storey,
      room.west + HAY_FROM_CORNER,
      room.south - HAY_FROM_CORNER,
      0.0,
    );
    self.stand(
      Piece::HayPile,
      room.storey,
      room.east - HAY_FROM_CORNER,
      room.south - HAY_FROM_CORNER,
      0.0,
    );
    self.against(Piece::Barrel, room, WallSide::West, middle_z);
    self.against(Piece::Crate { side: 0.7 }, room, WallSide::East, middle_z);
    self.against(Piece::Sack, room, WallSide::East, middle_z + 1.0);
  }
}
