//! A barracks dormitory, and a guard room.

use crate::furniture::Piece;
use crate::number::{real, whole};

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use super::palette::GREY_BLANKET;

/// Spacing of the cots along each wall, in metres. Same value as in
/// `renderer/interiors/rooms/barracks.js`, less a little: 2.6 there, for cots a quarter
/// wider than a real one.
const COT_SPACING: f64 = 2.2;

/// How far from the end walls the rows of cots keep, in metres.
const COT_MARGIN: f64 = 1.6;

/// Side of a soldier's kit box, in metres. Same value as in barracks.js.
const KIT_BOX: f64 = 0.55;

/// Length and width of the mess table, in metres. Same value as in barracks.js, with
/// the width brought to a trestle board's.
const TABLE: (f64, f64) = (2.4, 0.9);

/// Where the racks stand along the back wall, in metres either side of its middle. Same
/// value as in barracks.js.
const RACK_ASIDE: f64 = 2.2;

impl Furnisher {
  /// A dormitory: a row of cots down each side wall, heads to the wall, a kit box by
  /// each; weapon racks on the back wall, a brazier before them, the mess table in the
  /// middle.
  pub(super) fn dormitory(&mut self, room: &Room) {
    let storey = room.storey;
    let (middle_x, middle_z) = room.middle();
    let run = room.depth() - COT_MARGIN * 2.0;
    let cots = whole(run / COT_SPACING).max(1);
    let cot = Piece::Bed {
      blanket: GREY_BLANKET,
    };

    for at in 0..cots {
      let z = room.north + COT_MARGIN + run * (real(at) + 0.5) / real(cots);

      for (wall, inward) in [(WallSide::West, 1.0), (WallSide::East, -1.0)] {
        if self.against(cot, room, wall, z) {
          let foot = if wall == WallSide::West {
            room.west
          } else {
            room.east
          };

          self.stand(
            Piece::Crate { side: KIT_BOX },
            storey,
            foot + inward * (cot.extent().half_depth * 2.0 + KIT_BOX),
            z + cot.extent().half_width + KIT_BOX,
            0.0,
          );
        }
      }
    }

    for side in [-1.0, 1.0] {
      self.against(
        Piece::Rack,
        room,
        WallSide::North,
        middle_x + side * RACK_ASIDE,
      );
      self.against(
        Piece::Sconce { lit: true },
        room,
        WallSide::North,
        middle_x + side * RACK_ASIDE * 2.0,
      );
    }

    self.stand(Piece::Brazier, storey, middle_x, room.north + 2.2, 0.0);
    self.table_set(storey, (middle_x, middle_z + 1.0), TABLE, true);
  }

  /// A guard room: a weapon rack, a table and benches, a brazier, kit boxes.
  pub(super) fn guard_room(&mut self, room: &Room) {
    let storey = room.storey;
    let (middle_x, middle_z) = room.middle();

    self.first_fit(
      Piece::Rack,
      room,
      &[
        (WallSide::North, middle_x + RACK_ASIDE),
        (WallSide::East, middle_z),
        (WallSide::North, middle_x),
      ],
    );
    self.table_set(
      storey,
      (middle_x + room.width() / 6.0, middle_z + room.depth() / 8.0),
      (1.8, 0.8),
      false,
    );
    self.stand(
      Piece::Brazier,
      storey,
      middle_x + room.width() / 5.0,
      middle_z - room.depth() / 4.0,
      0.0,
    );
    self.first_fit(
      Piece::Crate { side: KIT_BOX },
      room,
      &[
        (WallSide::East, middle_z + 1.5),
        (WallSide::South, middle_x + room.width() / 3.0),
      ],
    );
    self.first_fit(
      Piece::Sconce { lit: true },
      room,
      &[
        (WallSide::North, middle_x - RACK_ASIDE / 2.0),
        (WallSide::East, middle_z - 1.0),
      ],
    );
  }
}
