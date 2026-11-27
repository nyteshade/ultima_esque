//! A house's living room or hall, and its kitchen.

use crate::furniture::Piece;

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::room::RoomUse;
use super::super::wall_side::WallSide;
use super::hearthside::HEARTH_OUT;
use super::palette::BLANKETS;
use super::pieces::{chair, cupboard, packing_crate, small_box, tub};

/// How far from a room's corner the middle of a box bed stands along the wall it is
/// built against, in metres: half its length and a hand's breadth off the side wall.
const BED_FROM_CORNER: f64 = 1.15;

/// How far before a box bed's middle the cradle stands, in metres: within reach of
/// whoever lies in the bed.
const CRADLE_OUT: f64 = 1.1;

/// Length and width of a house's table, in metres. Same value as the table in
/// `renderer/interiors/rooms/cottage.js`, with its width brought to a trestle board's.
const TABLE: (f64, f64) = (1.6, 0.8);

/// How far before the hearth the table stands, in metres: the apron, the stool and a
/// way between.
const TABLE_FROM_HEARTH: f64 = 2.9;

/// Size of a house's rug, in metres. Same value as in cottage.js.
const RUG: (f64, f64) = (2.4, 1.6);

/// How far apart the lights on a house's walls are, in metres of wall.
const LIGHTS: f64 = 5.0;

impl Furnisher {
  /// A living room: the table and benches before the hearth, a stool by the fire, a
  /// settle; a bed in a corner if the house has no chamber for one; and round the
  /// walls a dresser, a cupboard, chests, a barrel, sacks and the rest of a household's
  /// goods, in an order that differs from house to house.
  pub(super) fn living(&mut self, room: &Room, hearth: Option<(WallSide, f64)>) {
    let middle = room.middle();
    let blanket = self.pick(&BLANKETS, BLANKETS[0]);
    let sleeps_here = !self
      .plan
      .rooms
      .iter()
      .any(|other| matches!(other.purpose, RoomUse::Bedroom | RoomUse::Chamber));

    if sleeps_here {
      let away = hearth.map_or(WallSide::North, |(wall, _)| wall.opposite());
      let (from, to) = Self::wall_span(room, WallSide::North);
      let corner = if away == WallSide::East { to } else { from };
      let inward = if away == WallSide::East { -1.0 } else { 1.0 };

      let curtain = self.pick(&BLANKETS, BLANKETS[0]);
      let box_bed = Piece::BoxBed { blanket, curtain };

      if self.first_fit(
        box_bed,
        room,
        &[
          (WallSide::North, corner + inward * BED_FROM_CORNER),
          (WallSide::South, corner + inward * BED_FROM_CORNER),
          (WallSide::North, middle.0),
        ],
      ) && self.chance(0.5)
        && let Some(stood) = self.last()
      {
        let (sin, cos) = stood.turn.sin_cos();

        self.stand(
          Piece::Cradle { blanket },
          room.storey,
          stood.x + CRADLE_OUT * sin,
          stood.z + CRADLE_OUT * cos,
          stood.turn,
        );
      }
    }

    let before_hearth: Vec<(f64, f64)> = hearth
      .map(|(wall, along)| Self::before(room, wall, along, TABLE_FROM_HEARTH))
      .into_iter()
      .collect();
    let lengthwise = hearth.is_some_and(|(wall, _)| wall.runs_along_x());
    let table = self
      .table_somewhere(room, &before_hearth, TABLE, !lengthwise)
      .unwrap_or(middle);

    if let Some(hearth) = hearth {
      self.hearthside(room, hearth, true);
    }

    let goods = self.shuffled(&[
      Piece::Dresser,
      cupboard(),
      Piece::Chest,
      Piece::Barrel,
      Piece::Sack,
      Piece::Shelves,
      packing_crate(),
      Piece::SpinningWheel,
      Piece::Bench { width: 1.2 },
      Piece::Chest,
      small_box(),
      Piece::Sack,
    ]);
    let first = hearth.map_or(WallSide::North, |(wall, _)| wall.opposite());

    self.round_walls(room, first, &goods);
    self.rug(room, (table.0, table.1 + RUG.1 / 2.0), RUG, blanket);
    self.sconces(room, LIGHTS);
  }

  /// A kitchen: the cooking hearth with a stool by it, the work table in the middle of
  /// the floor with what is being made on it, and round the walls the dresser, the
  /// water tub, flour sacks, a cupboard and crates.
  pub(super) fn kitchen(&mut self, room: &Room, hearth: Option<(WallSide, f64)>) {
    let before_hearth: Vec<(f64, f64)> = hearth
      .map(|(wall, along)| Self::before(room, wall, along, HEARTH_OUT + 1.6))
      .into_iter()
      .collect();
    let turn = hearth.map_or(0.0, |(wall, _)| wall.facing());

    let tabled = self
      .somewhere(room, &before_hearth, Piece::WorkTable, turn)
      .is_some();

    if let Some(hearth) = hearth {
      self.hearthside(room, hearth, false);
    }

    let first = hearth.map_or(WallSide::North, |(wall, _)| wall.opposite());

    // In a kitchen too narrow for the table to stand free, it stands against a wall.
    if !tabled {
      self.must_have(room, first, Piece::WorkTable);
    }

    self.must_have(room, first, Piece::Dresser);

    let goods = self.shuffled(&[
      cupboard(),
      tub(),
      Piece::WashTub,
      Piece::ButterChurn,
      Piece::Sack,
      Piece::Shelves,
      packing_crate(),
      Piece::Sack,
      chair(),
      Piece::Barrel,
      small_box(),
    ]);

    self.round_walls(room, first, &goods);
    self.sconces(room, LIGHTS);
  }
}
