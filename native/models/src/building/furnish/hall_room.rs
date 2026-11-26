//! A town's common hall.

use crate::furniture::Piece;
use crate::number::{real, whole};

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use super::palette::BLANKETS;

/// Length and width of a hall table, in metres. Same value as the tables in
/// `renderer/interiors/rooms/hall.js`, with the width brought to a trestle board's.
const TABLE: (f64, f64) = (2.4, 0.9);

/// The floor each table is given along the hall, in metres.
const TABLE_BAY: f64 = 4.5;

/// How far in front of the hearth the tables keep clear, in metres: the rug and the
/// stools round the fire.
const HEARTH_APRON: f64 = 3.2;

/// Size of the rug before the hearth, in metres. Same value as in hall.js.
const RUG: (f64, f64) = (4.0, 2.6);

/// Spacing of things stood in a row along a wall, in metres.
const ROW_SPACING: f64 = 0.95;

impl Furnisher {
  /// A common hall: the hearth in the middle of the back wall with a rug and stools
  /// before it, rows of tables down both sides, barrels in one back corner and crates
  /// in the other, shelves, sconces.
  pub(super) fn common_hall(&mut self, room: &Room) {
    let storey = room.storey;
    let (middle_x, middle_z) = room.middle();
    let rug = self.pick(&BLANKETS, BLANKETS[0]);
    let half = room.width() / 2.0 - HEARTH_APRON / 2.0;
    let across = whole(half / TABLE_BAY).max(1);

    self.stand(
      Piece::Rug {
        width: RUG.0,
        depth: RUG.1,
        color: rug,
      },
      storey,
      middle_x,
      room.north + 2.6,
      0.0,
    );
    self.stand(Piece::Stool, storey, middle_x - 1.8, room.north + 2.0, 0.0);
    self.stand(Piece::Stool, storey, middle_x + 1.9, room.north + 2.1, 0.0);

    for side in [-1.0, 1.0] {
      for column in 0..across {
        let x = middle_x + side * (HEARTH_APRON / 2.0 + half * (real(column) + 0.5) / real(across));

        for z in [middle_z - room.depth() / 5.0, middle_z + room.depth() / 5.0] {
          self.table_set(storey, (x, z), TABLE, false);
        }
      }
    }

    for at in 0..3 {
      self.against(
        Piece::Barrel,
        room,
        WallSide::North,
        room.west + 0.6 + real(at) * ROW_SPACING,
      );
      self.against(
        Piece::Crate { side: 0.7 },
        room,
        WallSide::North,
        room.east - 0.6 - real(at) * ROW_SPACING,
      );
    }

    self.against(Piece::Shelves, room, WallSide::East, middle_z);
    self.against(Piece::Shelves, room, WallSide::West, middle_z);

    for x in [middle_x - room.width() / 3.0, middle_x + room.width() / 3.0] {
      self.against(Piece::Sconce { lit: true }, room, WallSide::North, x);
    }
  }
}
