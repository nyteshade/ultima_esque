//! A shop's front room and the workroom behind it.

use crate::furniture::Piece;

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use super::pieces::{chair, tool_rack, work_table};
use super::trade::Trade;

/// The greatest length of a shop's counter, in metres.
const COUNTER: f64 = 2.8;

/// How far the counter stands from the back wall of the shop, in metres: room for the
/// shopkeeper and the shelves behind him.
const BEHIND_COUNTER: f64 = 1.5;

/// How far the counter's end keeps from the side wall, in metres: out of the light of
/// a window there.
const COUNTER_FROM_WALL: f64 = 0.6;

/// How far before a work table's middle the seat at it stands, in metres.
const SEAT_OUT: f64 = 0.75;

/// The way left round one end of the counter, in metres.
const ROUND_COUNTER: f64 = 1.1;

impl Furnisher {
  /// The trade this building's shop follows, the same for every room of it.
  fn trade(&self) -> Trade {
    Trade::ALL
      .get(self.trade_roll() % Trade::ALL.len())
      .copied()
      .unwrap_or(Trade::Baker)
  }

  /// A shop: the counter across the room with the shelves of goods behind it, more
  /// shelves down the side walls, and the wares of its trade stood about the floor by
  /// the walls.
  pub(super) fn shop(&mut self, room: &Room) {
    let trade = self.trade();
    let length = COUNTER.min(room.width() - ROUND_COUNTER - 0.4);
    // The way round the counter is on the side the inside door is not.
    let counter_x = room.east - COUNTER_FROM_WALL - length / 2.0;

    if self.stand(
      Piece::Counter { width: length },
      room.storey,
      counter_x,
      room.north + BEHIND_COUNTER,
      0.0,
    ) {
      self.row(
        room,
        WallSide::North,
        (room.east - 0.1, room.west),
        &[Piece::Shelves, Piece::Shelves],
      );
    }

    let mut goods = vec![Piece::Shelves];

    goods.extend(trade.wares());
    goods.push(Piece::Shelves);
    goods.extend(trade.wares());

    self.round_walls(room, WallSide::East, &goods);
    self.sconces(room, 5.0);
  }

  /// A workroom: the work table with a seat at it and work on it, a rack of tools, and
  /// the stock and vessels of the trade round the walls.
  pub(super) fn workroom(&mut self, room: &Room) {
    let trade = self.trade();

    if let Some(stood) = self.somewhere(room, &[], work_table(), 0.0) {
      let (sin, cos) = stood.turn.sin_cos();

      self.on(&stood, Piece::Candle, (0.5, 0.0));
      self.on(&stood, Piece::Tableware, (-0.3, 0.0));
      self.stand(
        chair(),
        room.storey,
        stood.x + SEAT_OUT * sin,
        stood.z + SEAT_OUT * cos,
        stood.turn + std::f64::consts::PI,
      );
    }

    let mut goods = vec![tool_rack()];

    goods.extend(trade.works());

    self.round_walls(room, WallSide::West, &goods);
    self.sconces(room, 6.0);
  }
}
