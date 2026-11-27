//! A chapel: its nave, its chancel and its vestries.

use crate::furniture::Piece;
use crate::number::{real, whole};

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use std::f64::consts::PI;

use super::palette::{CHAPEL_TEAL, GOLD};
use super::pieces::{chandelier, cupboard, hanging, pew};

/// Half the width of the way up the middle of the nave, in metres.
const AISLE_HALF: f64 = 0.9;

/// How far short of the side walls the pews stop, in metres: a way down each side.
const SIDE_WAY: f64 = 1.0;

/// Spacing of the rows of pews, in metres: a seat and room to kneel.
const ROW_SPACING: f64 = 1.25;

/// How far from the chancel and from the door the pews keep, in metres.
const PEWS_FROM: (f64, f64) = (0.9, 1.7);

/// How far to one side of the middle way, and in from the door's wall, the font
/// stands, in metres: clear of the door's swing.
const FONT_ASIDE: f64 = 2.0;

/// Height of an altar's top, where its candles stand, in metres. Same value as the
/// altar's block in `renderer/interiors/furniture/altar.js`.
const ALTAR_TOP: f64 = 1.0;

/// How far from the altar's middle each candle stands, in metres. Same value as in
/// `renderer/interiors/rooms/sanctum.js`.
const CANDLE_ASIDE: f64 = 0.6;

/// How far out from the back wall the altar's middle stands, in metres: a way behind
/// it for the priest.
const ALTAR_OUT: f64 = 1.3;

impl Furnisher {
  /// A nave: two blocks of pews facing the chancel either side of the middle way, a
  /// runner up it from the door, benches along the walls for the old, lights. (The font by the door and the
  /// lectern at the chancel's step wait for their pieces.)
  pub(super) fn nave(&mut self, room: &Room) {
    let storey = room.storey;
    let (middle_x, _) = room.middle();
    let length = room.width() / 2.0 - AISLE_HALF - SIDE_WAY;
    let run = room.depth() - PEWS_FROM.0 - PEWS_FROM.1;
    let rows = whole(run / ROW_SPACING).max(1);

    for row in 0..rows {
      let z = room.north + PEWS_FROM.0 + ROW_SPACING * real(row);

      for side in [-1.0, 1.0] {
        self.stand(
          pew(length),
          storey,
          middle_x + side * (AISLE_HALF + length / 2.0),
          z,
          PI,
        );
      }
    }

    self.stand(
      Piece::Rug {
        width: AISLE_HALF * 1.5,
        depth: room.depth() - 0.6,
        color: CHAPEL_TEAL,
      },
      storey,
      middle_x,
      room.middle().1,
      0.0,
    );
    // The font stands inside the door, to one side of the way in; the lectern at the
    // chancel's step, to the other.
    self.stand(
      Piece::Font,
      storey,
      middle_x - FONT_ASIDE,
      room.south - FONT_ASIDE,
      0.0,
    );
    self.stand(
      Piece::Lectern,
      storey,
      middle_x + AISLE_HALF + 0.5,
      room.north + 0.45,
      PI,
    );

    if let Some((wheel, lift)) = chandelier(self.plan.headroom(storey)) {
      self.stand_lifted(wheel, storey, room.middle(), 0.0, lift);
    }

    self.round_walls(
      room,
      WallSide::West,
      &[
        Piece::Bench { width: 2.0 },
        Piece::Chest,
        Piece::Bench { width: 2.0 },
        cupboard(),
        Piece::Bench { width: 2.0 },
        Piece::Bench { width: 2.0 },
      ],
    );
    self.sconces(room, 4.0);
  }

  /// A chancel: the altar toward the back wall with its candles, a hanging either
  /// side of it, a rug before it.
  pub(super) fn sanctum(&mut self, room: &Room) {
    let storey = room.storey;
    let (middle_x, _) = room.middle();

    if self.stand(Piece::Altar, storey, middle_x, room.north + ALTAR_OUT, 0.0)
      && let Some(altar) = self.last()
    {
      for side in [-1.0, 1.0] {
        self.on_at(&altar, Piece::Candle, (side * CANDLE_ASIDE, 0.0), ALTAR_TOP);
      }
    }

    for side in [-1.0, 1.0] {
      self.stand(
        Piece::CandleStand,
        storey,
        middle_x + side * (CANDLE_ASIDE + 0.75),
        room.north + ALTAR_OUT + 0.3,
        0.0,
      );
      self.against(
        hanging(GOLD, self.plan.headroom(storey)),
        room,
        WallSide::North,
        middle_x + side * room.width() / 3.0,
      );
    }

    self.stand(
      Piece::Rug {
        width: room.width() - 1.2,
        depth: 1.2,
        color: CHAPEL_TEAL,
      },
      storey,
      middle_x,
      room.north + ALTAR_OUT + 1.4,
      0.0,
    );
    self.sconces(room, 3.0);
  }

  /// A vestry: the press the vestments hang in, chests of plate with a candle on one,
  /// a desk, a bench, shelves of candles and books.
  pub(super) fn vestry(&mut self, room: &Room) {
    let goods = self.shuffled(&[
      cupboard(),
      Piece::Chest,
      Piece::WritingDesk,
      Piece::Bench { width: 1.0 },
      Piece::Shelves,
      Piece::Chest,
    ]);

    self.round_walls(room, WallSide::North, &goods);

    let chest = self
      .plan
      .furniture
      .iter()
      .rev()
      .find(|placed| placed.piece == Piece::Chest && room.holds(placed.x, placed.z))
      .copied();

    if let Some(chest) = chest {
      self.on(&chest, Piece::Candle, (0.0, 0.0));
    }

    self.sconces(room, 2.0 * (room.width() + room.depth()));
  }
}
