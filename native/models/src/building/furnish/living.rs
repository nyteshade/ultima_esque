//! A cottage's living room, and a bedchamber.

use crate::furniture::Piece;

use super::super::furnisher::Furnisher;
use super::super::room::{Room, RoomUse};
use super::super::wall_side::WallSide;
use super::palette::BLANKETS;

/// How far from a room's corner the middle of a bed stands along the wall its head is
/// against, in metres: half the bed and a hand's breadth off the side wall.
const BED_FROM_CORNER: f64 = 0.7;

/// Length and width of a cottage's table, in metres. Same value as the table in
/// `renderer/interiors/rooms/cottage.js`, with its width brought to a trestle board's.
const TABLE: (f64, f64) = (1.6, 0.8);

/// Size of a cottage's rug, in metres. Same value as in cottage.js.
const RUG: (f64, f64) = (2.6, 1.8);

/// How far in front of the hearth a stool stands, in metres: near enough to tend the
/// pot, far enough not to scorch.
const STOOL_FROM_HEARTH: f64 = 1.6;

/// How far from a corner a barrel or a chest stands along its wall, in metres.
const CORNER_STAND: f64 = 0.7;

/// The least floor a bedchamber needs for a second bed, in square metres.
const SECOND_BED_FROM: f64 = 16.0;

/// Spacing of the beds in a large chamber, in metres: a bed and a way between.
const BED_SPACING: f64 = 1.9;

impl Furnisher {
  /// A cottage's living room: a table and benches toward the hearth, a stool by the
  /// fire, a barrel and a chest in the corners, shelves on a free wall, a rug, a
  /// sconce, and a bed in the far corner unless the cottage has a bedchamber for it.
  pub(super) fn living(&mut self, room: &Room, hearth_wall: Option<WallSide>) {
    let (middle_x, middle_z) = room.middle();
    let storey = room.storey;
    // Which way the hearth lies from the middle of the room, east or west.
    let toward = match hearth_wall {
      Some(WallSide::West) => -1.0,
      _ => 1.0,
    };
    let far_x = if toward > 0.0 { room.west } else { room.east };
    let near_x = if toward > 0.0 { room.east } else { room.west };
    let blanket = self.pick(&BLANKETS, BLANKETS[0]);
    let has_chamber = self
      .plan
      .rooms
      .iter()
      .any(|other| other.purpose == RoomUse::Bedroom);

    if !has_chamber {
      let bed = Piece::Bed { blanket };

      self.first_fit(
        bed,
        room,
        &[
          (WallSide::North, far_x + toward * BED_FROM_CORNER),
          (WallSide::North, middle_x),
          (WallSide::North, near_x - toward * BED_FROM_CORNER),
        ],
      );
    }

    let table_x = middle_x + toward * room.width() / 6.0;

    if !self.table_set(storey, (table_x, middle_z), TABLE, false) {
      self.table_set(storey, (middle_x, middle_z), TABLE, false);
    }

    self.stand(
      Piece::Stool,
      storey,
      near_x - toward * STOOL_FROM_HEARTH,
      middle_z - STOOL_FROM_HEARTH / 2.0,
      0.0,
    );

    let store = if self.chance(0.5) {
      Piece::Barrel
    } else {
      Piece::Crate { side: 0.6 }
    };

    self.first_fit(
      store,
      room,
      &[
        (WallSide::South, far_x + toward * CORNER_STAND),
        (WallSide::South, near_x - toward * CORNER_STAND),
        (WallSide::North, near_x - toward * CORNER_STAND),
      ],
    );
    self.first_fit(
      Piece::Shelves,
      room,
      &[
        (WallSide::North, middle_x + toward * room.width() / 5.0),
        (WallSide::North, middle_x - toward * room.width() / 5.0),
        (WallSide::South, middle_x + toward * room.width() / 4.0),
      ],
    );
    self.first_fit(
      Piece::Chest,
      room,
      &[
        (WallSide::South, middle_x + toward * room.width() / 3.0),
        (WallSide::North, middle_x),
      ],
    );
    self.stand(
      Piece::Rug {
        width: RUG.0,
        depth: RUG.1,
        color: blanket,
      },
      storey,
      middle_x - toward * room.width() / 8.0,
      middle_z + room.depth() / 6.0,
      0.0,
    );
    self.first_fit(
      Piece::Sconce { lit: true },
      room,
      &[
        (WallSide::North, middle_x - toward * room.width() / 3.0),
        (WallSide::North, middle_x),
      ],
    );
  }

  /// A bedchamber: a bed with its head to the back wall (two or three in a large guest
  /// chamber), a chest, shelves, a rug and a candle on the chest.
  pub(super) fn bedroom(&mut self, room: &Room) {
    let (middle_x, middle_z) = room.middle();
    let beds = if room.width() * room.depth() >= SECOND_BED_FROM {
      crate::number::whole((room.width() - BED_SPACING) / BED_SPACING).clamp(1, 4)
    } else {
      1
    };

    for at in 0..beds {
      let blanket = self.pick(&BLANKETS, BLANKETS[0]);
      let x =
        middle_x + (crate::number::real(at) - crate::number::real(beds - 1) / 2.0) * BED_SPACING;

      if !self.against(Piece::Bed { blanket }, room, WallSide::North, x) {
        self.against(Piece::Bed { blanket }, room, WallSide::South, x);
      }
    }

    let chest = Piece::Chest;

    if self.first_fit(
      chest,
      room,
      &[
        (WallSide::East, middle_z),
        (WallSide::West, middle_z),
        (WallSide::South, middle_x + room.width() / 4.0),
      ],
    ) && let Some(stood) = self.plan.furniture.last().copied()
    {
      self.stand_lifted(
        Piece::Candle,
        room.storey,
        (stood.x, stood.z),
        0.0,
        chest.extent().height,
      );
    }

    self.first_fit(
      Piece::Shelves,
      room,
      &[
        (WallSide::South, middle_x - room.width() / 4.0),
        (WallSide::West, middle_z + room.depth() / 4.0),
        (WallSide::East, middle_z + room.depth() / 4.0),
      ],
    );
    let rug = self.pick(&BLANKETS, BLANKETS[0]);

    self.stand(
      Piece::Rug {
        width: RUG.1,
        depth: RUG.0 / 2.0,
        color: rug,
      },
      room.storey,
      middle_x,
      middle_z + room.depth() / 5.0,
      0.0,
    );
  }
}
