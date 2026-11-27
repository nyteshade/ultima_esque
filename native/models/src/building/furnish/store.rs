//! Rooms things are kept in: a store, a buttery, a pantry, a granary.

use crate::furniture::Piece;
use crate::number::{real, whole};

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use super::pieces::{cask, grain_bin, packing_crate, sacks, small_box, work_table};

impl Furnisher {
  /// Fills a room's walls with `goods`, over and over, until it is as full as such
  /// rooms are or nothing more fits.
  fn stock(&mut self, room: &Room, first: WallSide, goods: &[Piece]) {
    let mut all = Vec::new();

    for _ in 0..STOCK_ROUNDS {
      all.extend(self.shuffled(goods));
    }

    self.round_walls(room, first, &all);

    // A large store has more floor than wall: what the walls do not hold is stacked in
    // islands down the middle, with ways between.
    let across = whole((room.width() - ISLAND_FROM_WALL * 2.0) / ISLAND_BAY);
    let down = whole((room.depth() - ISLAND_FROM_WALL * 2.0) / ISLAND_BAY);

    for row in 0..down {
      for column in 0..across {
        let x = room.west
          + ISLAND_FROM_WALL
          + (room.width() - ISLAND_FROM_WALL * 2.0) * (real(column) + 0.5) / real(across);
        let z = room.north
          + ISLAND_FROM_WALL
          + (room.depth() - ISLAND_FROM_WALL * 2.0) * (real(row) + 0.5) / real(down);

        for (at, &piece) in goods.iter().take(ISLAND.len()).enumerate() {
          let Some(&(aside_x, aside_z)) = ISLAND.get(at) else {
            continue;
          };

          if piece.extent().half_width <= ISLAND_PIECE && !self.full(room) {
            self.stand(piece, room.storey, x + aside_x, z + aside_z, 0.0);
          }
        }
      }
    }
  }

  /// A store room: barrels, crates and sacks ranked along the walls with shelves among
  /// them.
  pub(super) fn store(&mut self, room: &Room) {
    self.stock(
      room,
      WallSide::North,
      &[
        Piece::Barrel,
        packing_crate(),
        Piece::Sack,
        Piece::Barrel,
        Piece::Shelves,
        Piece::Sack,
        packing_crate(),
        small_box(),
      ],
    );
    self.sconces(room, 2.0 * (room.width() + room.depth()));
  }

  /// A buttery: casks of ale and wine on their stillage down the walls, shelves of
  /// cups and jugs, a table to fill them at.
  pub(super) fn buttery(&mut self, room: &Room) {
    self.stock(
      room,
      WallSide::East,
      &[cask(), cask(), cask(), Piece::Shelves, cask(), small_box()],
    );

    if let Some(stood) = self.somewhere(room, &[], work_table(), std::f64::consts::FRAC_PI_2) {
      self.on(&stood, Piece::Tableware, (0.3, 0.0));
      self.on(&stood, Piece::Candle, (-0.4, 0.0));
    }

    self.sconces(room, 2.0 * (room.width() + room.depth()));
  }

  /// A pantry: shelves of bread and dry goods, flour in sacks, bins and crates.
  pub(super) fn pantry(&mut self, room: &Room) {
    self.stock(
      room,
      WallSide::East,
      &[
        Piece::Shelves,
        sacks(),
        grain_bin(),
        Piece::Shelves,
        sacks(),
        packing_crate(),
      ],
    );
    self.sconces(room, 2.0 * (room.width() + room.depth()));
  }

  /// A grain floor: bins down the walls and sacks waiting between them, the sack
  /// hoist's windlass on the open floor.
  pub(super) fn granary(&mut self, room: &Room) {
    // The hoist the sacks come up by stands out on the floor.
    self.somewhere(room, &[], Piece::Windlass, 0.0);
    self.stock(
      room,
      WallSide::North,
      &[
        grain_bin(),
        grain_bin(),
        sacks(),
        grain_bin(),
        sacks(),
        sacks(),
      ],
    );
    self.sconces(room, 2.0 * (room.width() + room.depth()));
  }
}

/// How far from the walls the islands of a large store keep, in metres: the goods along
/// the wall and a way past them.
const ISLAND_FROM_WALL: f64 = 2.1;

/// The floor each island is given, in metres each way: four pieces and a way round.
const ISLAND_BAY: f64 = 2.6;

/// Where the pieces of an island stand about its middle, in metres.
const ISLAND: [(f64, f64); 4] = [(-0.42, -0.42), (0.42, -0.42), (-0.42, 0.42), (0.42, 0.42)];

/// The greatest half width of a piece stacked in an island, in metres: barrels, sacks,
/// crates and bins, not shelves.
const ISLAND_PIECE: f64 = 0.46;

/// How many times over a store's list of goods is laid out along its walls: more than
/// any store here has wall for, so it is the room's fullness that stops it.
const STOCK_ROUNDS: usize = 8;
