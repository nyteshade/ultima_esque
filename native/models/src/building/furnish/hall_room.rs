//! A town's common hall.

use crate::furniture::Piece;
use crate::number::{real, whole};

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use std::f64::consts::FRAC_PI_2;

use super::palette::KEEP_BLUE;
use super::pieces::{chair, chandelier, hanging, packing_crate};

/// Length and width of the speaker's table, in metres: the board the aldermen sit
/// behind, across the head of the hall.
const HEAD_TABLE: (f64, f64) = (3.0, 0.9);

/// How far from the end wall the head table's middle stands, in metres: the chairs
/// behind it and a way past them.
const HEAD_TABLE_OUT: f64 = 2.3;

/// How far from the head table the first row of benches is, in metres: the floor
/// whoever speaks stands on.
const SPEAKING_FLOOR: f64 = 3.2;

/// Spacing of the rows of benches, in metres: a seat and knee room.
const ROW_SPACING: f64 = 1.5;

/// Half the width of the way down the middle of the hall between the two blocks of
/// benches, in metres.
const AISLE_HALF: f64 = 1.0;

/// How far short of the side walls the benches stop, in metres: a way down each side.
const SIDE_WAY: f64 = 1.1;

impl Furnisher {
  /// A common hall: the speaker's table across the west end with chairs behind it and
  /// the records chest beside, rows of benches facing it either side of a middle way,
  /// stools by the hearth, shelves of rolls, a hanging, lights.
  pub(super) fn common_hall(&mut self, room: &Room, hearth: Option<(WallSide, f64)>) {
    let storey = room.storey;
    let (_, middle_z) = room.middle();
    let head_x = room.west + HEAD_TABLE_OUT;
    let table = Piece::Table {
      width: HEAD_TABLE.1,
      depth: HEAD_TABLE.0,
    };

    if self.stand(table, storey, head_x, middle_z, 0.0)
      && let Some(stood) = self.last()
    {
      for along in [-1.0, 0.0, 1.0] {
        self.stand(
          chair(),
          storey,
          head_x - HEAD_TABLE.1 / 2.0 - 0.35,
          middle_z + along,
          FRAC_PI_2,
        );
        self.on(&stood, Piece::Tableware, (0.0, along));
      }

      self.on(&stood, Piece::Candle, (0.0, 0.5));
    }

    let bench = Piece::Bench {
      width: room.depth() / 2.0 - AISLE_HALF - SIDE_WAY,
    };
    let run = room.east - SIDE_WAY - (head_x + SPEAKING_FLOOR);
    let rows = whole(run / ROW_SPACING);

    for row in 0..rows {
      let x = head_x + SPEAKING_FLOOR + ROW_SPACING * real(row);

      for side in [-1.0, 1.0] {
        let z = middle_z + side * (AISLE_HALF + bench.extent().half_width);

        self.stand(bench, storey, x, z, FRAC_PI_2);
      }
    }

    if let Some(hearth) = hearth {
      self.hearthside(room, hearth, true);
    }

    self.row(
      room,
      WallSide::West,
      Self::wall_span(room, WallSide::West),
      &[
        Piece::RecordsChest,
        Piece::Shelves,
        Piece::WritingDesk,
        Piece::Shelves,
        Piece::RecordsChest,
      ],
    );
    self.row(
      room,
      WallSide::East,
      Self::wall_span(room, WallSide::East),
      &[
        Piece::Barrel,
        Piece::Barrel,
        packing_crate(),
        Piece::Bench { width: 2.0 },
      ],
    );

    for along in [
      room.west + room.width() / 4.0,
      room.east - room.width() / 4.0,
    ] {
      self.against(
        hanging(KEEP_BLUE, self.plan.headroom(storey)),
        room,
        WallSide::North,
        along,
      );
    }

    for share in [0.12, 0.38, 0.62, 0.88] {
      self.against(
        hanging(KEEP_BLUE, self.plan.headroom(storey)),
        room,
        WallSide::South,
        room.west + room.width() * share,
      );
    }

    self.must_have(
      room,
      WallSide::South,
      Piece::CoatPegs {
        width: 2.0,
        cloak: KEEP_BLUE,
      },
    );

    if let Some((wheel, lift)) = chandelier(self.plan.headroom(storey)) {
      for share in [0.3, 0.7] {
        self.stand_lifted(
          wheel,
          storey,
          (room.west + room.width() * share, middle_z),
          0.0,
          lift,
        );
      }
    }

    self.sconces(room, 5.0);
  }
}
