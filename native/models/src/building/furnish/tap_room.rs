//! An inn's tap room.

use crate::furniture::Piece;
use crate::number::{real, whole};

use std::f64::consts::FRAC_PI_2;

use super::super::furnisher::Furnisher;
use super::super::opening::WallRef;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use super::hearthside::HEARTH_OUT;
use super::palette::BLANKETS;
use super::pieces::{bar_counter, cask, packing_crate};

/// The greatest length of the bar, in metres. Same value as the counter in
/// `renderer/interiors/rooms/inn.js`, near enough: 5.5 there.
const BAR: f64 = 4.2;

/// How far the middle of the bar stands from the back wall, in metres: the casks on
/// their stillage (0.7 m) and a metre for the keeper to draw from them.
const BEHIND_BAR: f64 = 2.0;

/// How far from the west wall the bar starts, in metres: clear of the stair that runs
/// up that wall.
const BAR_FROM_STAIR: f64 = 1.5;

/// How far before the bar's middle the stools at it stand, in metres.
const BAR_STOOL: f64 = 0.52;

/// How far from the middle of a cask stood on end for a table its stools stand, in
/// metres.
const STOOL_BY_CASK: f64 = 0.7;

/// How far before the bar the tables start, in metres: where drinkers stand at it.
const BEFORE_BAR: f64 = 1.5;

/// Length and width of a tavern table, in metres: a two-foot trestle board eight sit
/// at, four a side.
const TABLE: (f64, f64) = (2.4, 0.6);

/// The floor a bench takes between two tables, in metres: its seat and knee room each
/// side.
const BENCH_ROOM: f64 = 0.5;

/// How far the tables' ends stand off the front wall, in metres.
const TABLE_FROM_WALL: f64 = 0.06;

/// How far short of the street door's jamb the rank of tables stops, in metres: the
/// width kept clear beside a doorway, and a finger.
const BESIDE_DOOR: f64 = 0.22;

/// How far from the west wall the rank of tables starts, in metres: clear of the foot
/// of the stair that runs up that wall, with a way past to it.
const TABLES_FROM_STAIR: f64 = 1.45;

/// Size of the rug before the hearth, in metres.
const RUG: (f64, f64) = (2.2, 1.4);

impl Furnisher {
  /// An inn's tap room: the bar along the back with casks and shelves of mugs behind
  /// it, the great hearth with its settle, a rank of long tables and shared benches
  /// end-on to the front wall, casks stood on end for tables on the open floor,
  /// barrels and crates under the stair's side, lights on the walls.
  pub(super) fn tap_room(&mut self, room: &Room, hearth: Option<(WallSide, f64)>) {
    let storey = room.storey;
    let length = BAR.min(room.width() / 2.0);
    let bar_west = room.west + BAR_FROM_STAIR;
    let bar_z = room.north + BEHIND_BAR;

    if self.stand(
      bar_counter(length),
      storey,
      bar_west + length / 2.0,
      bar_z,
      0.0,
    ) {
      self.row(
        room,
        WallSide::North,
        (bar_west, bar_west + length),
        &[cask(), cask(), Piece::Shelves, cask(), cask()],
      );
    }

    for at in [-1.0, 0.0, 1.0] {
      self.stand(
        Piece::Stool,
        storey,
        bar_west + length / 2.0 + at * length / 3.0,
        bar_z + BAR_STOOL,
        0.0,
      );
    }

    // The tables stand end-on to the front wall in a rank from the stair's side to the
    // door, a bench between each two and one at each end of the rank: the benches are
    // shared, so six tables' worth of sitters need only four benches' worth of floor.
    let door = self
      .plan
      .openings
      .iter()
      .find(|opening| {
        opening.storey == storey
          && opening.wall == WallRef::Outer(WallSide::South)
          && opening.is_way_through()
          && opening.along > room.west
          && opening.along < room.east
      })
      .map_or(room.east, |opening| opening.along - opening.width / 2.0);
    let bench = Piece::Bench {
      width: TABLE.0 - 0.2,
    };
    let pitch = TABLE.1 + BENCH_ROOM;
    let rank = (room.west + TABLES_FROM_STAIR, door - BESIDE_DOOR);
    let tables = whole((rank.1 - rank.0 - BENCH_ROOM) / pitch);
    let table_z = room.south - TABLE_FROM_WALL - TABLE.0 / 2.0;

    for at in 0..=tables {
      let x = rank.0 + BENCH_ROOM / 2.0 + pitch * real(at);

      self.stand(bench, storey, x, table_z, FRAC_PI_2);

      if at < tables
        && self.stand(
          Piece::Table {
            width: TABLE.0,
            depth: TABLE.1,
          },
          storey,
          x + pitch / 2.0,
          table_z,
          FRAC_PI_2,
        )
        && let Some(stood) = self.last()
      {
        for along in [-0.8, -0.25, 0.3, 0.85] {
          self.on(&stood, Piece::Tableware, (along, 0.0));
        }

        self.on(&stood, Piece::Candle, (0.0, 0.0));
      }
    }

    let floor = (
      rank.0,
      room.east,
      bar_z + BEFORE_BAR,
      table_z - TABLE.0 / 2.0 - 0.9,
    );

    if let Some(hearth) = hearth {
      let rug = self.pick(&BLANKETS, BLANKETS[0]);
      let at = Self::before(room, hearth.0, hearth.1, HEARTH_OUT + RUG.1 / 2.0 + 0.2);
      let (width, depth) = if hearth.0.runs_along_x() {
        RUG
      } else {
        (RUG.1, RUG.0)
      };

      self.hearthside(room, hearth, true);
      self.stand(
        Piece::Rug {
          width,
          depth,
          color: rug,
        },
        storey,
        at.0,
        at.1,
        0.0,
      );
    }

    // Where no table fits, a cask stood on end with a stool either side of it.
    for (share_x, share_z) in [(0.12, 0.5), (0.42, 0.5), (0.72, 0.6), (0.9, 1.6)] {
      let x = floor.0 + (floor.1 - floor.0) * share_x;
      let z = floor.2 + (floor.3 - floor.2) * share_z;

      if self.stand(Piece::Barrel, storey, x, z, 0.0) {
        for side in [-1.0, 1.0] {
          self.stand(Piece::Stool, storey, x + side * STOOL_BY_CASK, z, 0.0);
        }
      }
    }

    // What is left of the walls: a cask stood on end for a table with stools by it,
    // crates and barrels of stock.
    let stock = self.shuffled(&[
      Piece::Barrel,
      Piece::Stool,
      packing_crate(),
      Piece::Bench { width: 1.4 },
      Piece::Barrel,
      Piece::Stool,
      Piece::Stool,
      Piece::Bench { width: 1.4 },
      Piece::Barrel,
    ]);

    self.round_walls(room, WallSide::East, &stock);

    let cloak = self.pick(&BLANKETS, BLANKETS[0]);

    self.must_have(room, WallSide::West, Piece::CoatPegs { width: 1.6, cloak });
    self.sconces(room, 4.0);
  }
}
