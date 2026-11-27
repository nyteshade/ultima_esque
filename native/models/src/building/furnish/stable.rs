//! A stable and its hay loft.

use std::f64::consts::PI;

use crate::furniture::Piece;
use crate::number::{real, whole};

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use super::pieces::{grain_bin, manger, packing_crate, tub};

/// Width of a standing stall, in metres: 1.8, six feet, the old rule for a riding
/// horse.
const STALL_WIDTH: f64 = 1.8;

/// Length of a stall's partition, in metres: 2.7, nine feet from the manger to the
/// heel post.
const STALL_LENGTH: f64 = 2.7;

/// How far from a wall the middle of a heap of hay lies, in metres: its own radius and
/// a little.
const HAY_FROM_WALL: f64 = 1.05;

/// Spacing of the heaps in a hay loft, in metres: forked up close together.
const HAY_SPACING: f64 = 2.3;

/// How high up the wall the loft's ladder reaches, in metres: to the plate of its low
/// side wall.
const LOFT_LADDER: f64 = 1.3;

impl Furnisher {
  /// A row of stalls along the east or the west wall of a stable between two z: a
  /// partition between each stall and the next and a manger with its hay rack at the
  /// head of each.
  fn stalls(&mut self, room: &Room, wall: WallSide, span: (f64, f64)) {
    let count = whole((span.1 - span.0) / STALL_WIDTH);
    let out = if wall == WallSide::East { -1.0 } else { 1.0 };
    let edge = if wall == WallSide::East {
      room.east
    } else {
      room.west
    };
    // A partition's head post, at its own west end, goes to the wall.
    let turn = if wall == WallSide::East { PI } else { 0.0 };

    for at in 0..=count {
      let z = span.0 + STALL_WIDTH * real(at);

      if at > 0 && at < count {
        self.stand(
          Piece::StallPartition {
            length: STALL_LENGTH,
          },
          room.storey,
          edge + out * STALL_LENGTH / 2.0,
          z,
          turn,
        );
      }

      if at < count {
        self.against(manger(), room, wall, z + STALL_WIDTH / 2.0);
      }
    }
  }

  /// A stable: stalls down the east wall and along the west wall clear of the stair,
  /// each with its manger and hay rack; saddles and bridles on their pegs; hay forked
  /// into a corner; the water butt, the corn bins, sacks of oats and buckets along the
  /// rest of the walls; the way from the door up the middle kept clear.
  pub(super) fn stable(&mut self, room: &Room) {
    let (_, middle_z) = room.middle();

    self.stalls(room, WallSide::East, (room.north + 0.1, room.south - 0.1));
    self.stalls(room, WallSide::West, (middle_z + 0.2, room.south - 0.1));

    for along in [3.4, 5.4] {
      self.stand(
        Piece::HayPile,
        room.storey,
        room.west + HAY_FROM_WALL * along,
        room.north + HAY_FROM_WALL,
        0.0,
      );
    }

    let feed = [
      Piece::TackPegs,
      Piece::TackPegs,
      grain_bin(),
      Piece::Barrel,
      tub(),
      Piece::Sack,
      Piece::TackPegs,
      packing_crate(),
      Piece::Sack,
      tub(),
    ];

    self.row(
      room,
      WallSide::North,
      Self::wall_span(room, WallSide::North),
      &feed,
    );
    self.row(
      room,
      WallSide::South,
      Self::wall_span(room, WallSide::South),
      &feed,
    );
    self.sconces(room, 2.0 * (room.width() + room.depth()));
  }

  /// A hay loft: heaps of hay over the floor, as near together as leaves a way from
  /// the stair's head, and a ladder against the end wall for the top of the heap.
  pub(super) fn hay_loft(&mut self, room: &Room) {
    self.hay(room, (room.west, room.east), HAY_SPACING);
    self.against(
      Piece::Ladder {
        height: LOFT_LADDER,
      },
      room,
      WallSide::East,
      room.middle().1 + 1.5,
    );
  }

  /// Heaps hay over a room's floor between two x, a heap every `spacing` metres, until
  /// the room is as full as such rooms are.
  pub(super) fn hay(&mut self, room: &Room, span: (f64, f64), spacing: f64) {
    let across = whole((span.1 - span.0) / spacing);
    let down = whole(room.depth() / spacing);

    for row in 0..down {
      for column in 0..across {
        if self.full(room) {
          return;
        }

        // Every other row is set half a heap along, so the heaps close up like stacked
        // shot and leave no floor shut in between four of them.
        let shift = if row % 2 == 1 && column + 1 < across {
          0.5
        } else {
          0.0
        };

        self.stand(
          Piece::HayPile,
          room.storey,
          span.0 + (span.1 - span.0) * (real(column) + 0.5 + shift) / real(across),
          room.north + room.depth() * (real(row) + 0.5) / real(down),
          0.0,
        );
      }
    }
  }
}
