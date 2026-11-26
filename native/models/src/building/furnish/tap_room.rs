//! An inn's tap room.

use crate::furniture::Piece;
use crate::number::{real, whole};

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use super::palette::BLANKETS;

/// Length of the counter, in metres. Same value as the counter in
/// `renderer/interiors/rooms/inn.js`, near enough: 5.5 there.
const COUNTER: f64 = 5.0;

/// How far the counter stands from the back wall, in metres: room for the keeper and
/// the barrels behind it. (inn.js: about 2.2.)
const BEHIND_COUNTER: f64 = 2.2;

/// Spacing of the barrels behind the counter, in metres. Same value as in inn.js.
const BARREL_SPACING: f64 = 1.0;

/// How many barrels stand behind the counter. Same value as in inn.js.
const BARRELS: usize = 3;

/// Length and width of a tavern table, in metres. Same value as the larger table in
/// inn.js, with its width brought to a trestle board's.
const TABLE: (f64, f64) = (2.4, 0.9);

/// The floor each table is given, in metres along the room and across it: a table, its
/// benches and a way round them.
const TABLE_BAY: (f64, f64) = (4.2, 3.0);

/// Size of the rug before the hearth, in metres. Same value as in inn.js.
const RUG: (f64, f64) = (3.4, 2.0);

impl Furnisher {
  /// An inn's tap room: the counter along the back at the west end with barrels and
  /// shelves behind it, tables with benches filling the floor in front, stools by the
  /// hearth, sconces on the walls.
  pub(super) fn tap_room(&mut self, room: &Room) {
    let storey = room.storey;
    let (middle_x, _) = room.middle();
    let counter_x = room.west + room.width() * 0.3;
    let counter_z = room.north + BEHIND_COUNTER;

    self.stand(
      Piece::Counter { width: COUNTER },
      storey,
      counter_x,
      counter_z,
      0.0,
    );

    for at in 0..BARRELS {
      let x = counter_x + (real(at) - real(BARRELS - 1) / 2.0) * BARREL_SPACING - COUNTER / 4.0;

      self.against(Piece::Barrel, room, WallSide::North, x);
    }

    self.against(
      Piece::Shelves,
      room,
      WallSide::North,
      counter_x + COUNTER / 3.0,
    );

    // Tables fill the floor south of the counter, a bay each.
    let floor_north = counter_z + 1.2;
    let across = whole(room.width() / TABLE_BAY.0).max(1);
    let down = whole((room.south - floor_north) / TABLE_BAY.1).max(1);

    for row in 0..down {
      for column in 0..across {
        let x = room.west + room.width() * (real(column) + 0.5) / real(across);
        let z = floor_north + (room.south - floor_north) * (real(row) + 0.5) / real(down);

        self.table_set(storey, (x, z), TABLE, false);
      }
    }

    let rug = self.pick(&BLANKETS, BLANKETS[0]);

    self.stand(
      Piece::Rug {
        width: RUG.1,
        depth: RUG.0,
        color: rug,
      },
      storey,
      room.east - 2.6,
      0.0,
      0.0,
    );
    self.stand(Piece::Stool, storey, room.east - 2.0, 1.3, 0.0);
    self.stand(Piece::Stool, storey, room.east - 2.1, -1.3, 0.0);

    for x in [room.west + 1.0, middle_x + 1.5] {
      self.against(Piece::Sconce { lit: true }, room, WallSide::North, x);
    }

    self.against(
      Piece::Sconce { lit: false },
      room,
      WallSide::West,
      room.south - 1.5,
    );
  }
}
