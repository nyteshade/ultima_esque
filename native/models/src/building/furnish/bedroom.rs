//! Bedchambers: a plain or a guest bedroom, a house's best chamber, a garret.

use crate::furniture::Piece;

use super::super::furnisher::Furnisher;
use super::super::roof::{RidgeAxis, RoofForm};
use super::super::room::Room;
use super::super::wall_side::WallSide;
use super::palette::BLANKETS;
use super::pieces::{bed, chair, cupboard, hanging, packing_crate, pallet, small_box, washstand};
use crate::number::{real, whole};

/// How far from a room's side wall the side of a bed stands, in metres: room to tuck
/// the blanket in.
const BED_FROM_CORNER: f64 = 0.15;

/// How far beyond a bed's foot the middle of the chest there stands, in metres.
const FOOT_CHEST: f64 = 0.35;

/// The floor a bedroom must have for a second bed, in square metres.
const SECOND_BED_FROM: f64 = 9.5;

/// How far from a garret's corner the first pallet's middle lies, in metres.
const PALLET_FROM_CORNER: f64 = 0.7;

/// The floor a bedroom must have for a third bed, and for the second to be certain,
/// in square metres: a family's or a household's shared chamber.
const THIRD_BED_FROM: f64 = 16.0;

/// Spacing of pallets along a garret's wall, in metres: a pallet and a way between.
const PALLET_SPACING: f64 = 1.9;

/// The floor of a garret each sleeper has, in square metres: a garret is half store.
const GARRET_FLOOR_EACH: f64 = 14.0;

/// Length of a bedroom's rail of pegs, in metres: four pegs.
const PEGS: f64 = 0.8;

/// Size of a bedside rug, in metres.
const RUG: (f64, f64) = (1.6, 0.9);

/// How far before a chamber table's middle its chair stands, in metres.
const SEAT_OUT: f64 = 0.7;

/// Size of a chamber's table, in metres: to write or eat at alone.
const TABLE: (f64, f64) = (1.1, 0.7);

impl Furnisher {
  /// Stands a bed with its head to a wall, in the first corner of the room it fits,
  /// trying the walls from `first` round. Returns the wall it went against.
  fn bed_in_a_corner(&mut self, room: &Room, first: WallSide, great: bool) -> Option<WallSide> {
    let blanket = self.pick(&BLANKETS, BLANKETS[0]);
    let piece = if great {
      Piece::DoubleBed { blanket }
    } else {
      bed(blanket)
    };
    let from_corner = piece.extent().half_width + BED_FROM_CORNER;
    let start = WallSide::ALL.iter().position(|&wall| wall == first)?;

    (0..WallSide::ALL.len())
      .find_map(|turn| {
        let wall = *WallSide::ALL.get((start + turn) % WallSide::ALL.len())?;
        let (from, to) = Self::wall_span(room, wall);
        let inward = (to - from).signum() * from_corner;

        self
          .first_fit(
            piece,
            room,
            &[
              (wall, from + inward),
              (wall, to - inward),
              (wall, f64::midpoint(from, to)),
              (wall, from + (to - from) / 4.0),
              (wall, to - (to - from) / 4.0),
            ],
          )
          .then_some(wall)
      })
      .inspect(|&wall| {
        // A chest at the bed's foot, where there is floor for one.
        if let Some(stood) = self.last() {
          let (sin, cos) = stood.turn.sin_cos();
          let out = stood.piece.extent().half_depth + FOOT_CHEST;

          self.facing(
            Piece::Chest,
            room.storey,
            (stood.x + out * sin, stood.z + out * cos),
            wall.opposite(),
          );
        }
      })
  }

  /// Stands a candle on the first piece like `on` in the room, if there is one.
  fn candle_on(&mut self, room: &Room, on: Piece) {
    let base = self
      .plan
      .furniture
      .iter()
      .rev()
      .find(|placed| {
        placed.storey == room.storey && placed.piece == on && room.holds(placed.x, placed.z)
      })
      .copied();

    if let Some(base) = base {
      self.on(&base, Piece::Candle, (0.0, 0.0));
    }
  }

  /// A bedroom or an inn's guest room: a bed with its head to the wall (two where there
  /// is floor for them), and beside it a chest, a washstand with a candle, a stool, a
  /// box; a rug by the bed.
  pub(super) fn bedroom(&mut self, room: &Room) {
    let first = self.pick(
      &[WallSide::North, WallSide::East, WallSide::West],
      WallSide::North,
    );
    let wall = self.bed_in_a_corner(room, first, false);

    let floor = self.plan.room_floor(room);

    if floor >= SECOND_BED_FROM && (floor >= THIRD_BED_FROM || self.chance(0.6)) {
      self.bed_in_a_corner(room, wall.map_or(first, WallSide::opposite), false);
    }

    if floor >= THIRD_BED_FROM {
      self.bed_in_a_corner(room, WallSide::South, false);
    }

    let beside = wall.unwrap_or(first).opposite();

    self.must_have(room, beside, Piece::Chest);
    self.must_have(room, beside, washstand());

    let goods = self.shuffled(&[
      Piece::Stool,
      small_box(),
      Piece::Chest,
      Piece::Bench { width: 1.2 },
      cupboard(),
      Piece::Chest,
      small_box(),
    ]);

    self.round_walls(room, wall.unwrap_or(first).opposite(), &goods);

    // A large bedroom has floor for a table to sit at.
    if !self.full(room)
      && let Some(stood) = self.somewhere(
        room,
        &[],
        Piece::Table {
          width: TABLE.0,
          depth: TABLE.1,
        },
        0.0,
      )
    {
      let (sin, cos) = stood.turn.sin_cos();

      self.on(&stood, Piece::Tableware, (0.0, 0.0));
      self.stand(
        Piece::Stool,
        room.storey,
        stood.x + SEAT_OUT * sin,
        stood.z + SEAT_OUT * cos,
        0.0,
      );
    }

    self.candle_on(room, Piece::Chest);
    self.bedside_rug(room);

    let cloak = self.pick(&BLANKETS, BLANKETS[0]);

    self.must_have(room, beside, Piece::CoatPegs { width: PEGS, cloak });
    self.sconces(room, 2.0 * (room.width() + room.depth()));
  }

  /// A rug in the middle of the room's floor.
  fn bedside_rug(&mut self, room: &Room) {
    let color = self.pick(&BLANKETS, BLANKETS[0]);
    let (x, z) = room.middle();

    self.rug(room, (x, z), RUG, color);
  }

  /// A best chamber: the great bed, a wardrobe, chests, a table with a chair and a
  /// candle, a washstand, a hanging on the wall.
  pub(super) fn chamber(&mut self, room: &Room) {
    let wall = self.bed_in_a_corner(room, WallSide::North, true);
    let table = Piece::Table {
      width: TABLE.0,
      depth: TABLE.1,
    };

    if let Some(stood) = self.somewhere(room, &[], table, 0.0) {
      let (sin, cos) = stood.turn.sin_cos();

      self.on(&stood, Piece::Candle, (0.3, 0.0));
      self.on(&stood, Piece::Tableware, (-0.2, 0.0));
      self.stand(
        chair(),
        room.storey,
        stood.x + SEAT_OUT * sin,
        stood.z + SEAT_OUT * cos,
        stood.turn + std::f64::consts::PI,
      );
    }

    self.must_have(room, WallSide::East, washstand());

    let goods = self.shuffled(&[
      cupboard(),
      Piece::Chest,
      Piece::RecordsChest,
      Piece::Chest,
      Piece::WritingDesk,
      Piece::Shelves,
      small_box(),
    ]);
    // A great chamber has wall for more: seats, more chests, a second press.
    let more = self.shuffled(&[
      Piece::Settle { width: 1.6 },
      Piece::Chest,
      Piece::Bench { width: 1.4 },
      cupboard(),
      Piece::ArmourStand,
      Piece::Chest,
      Piece::Settle { width: 1.6 },
      Piece::Chest,
      Piece::Bench { width: 1.4 },
    ]);
    let goods = [goods, more].concat();

    self.round_walls(room, wall.unwrap_or(WallSide::North).opposite(), &goods);
    self.candle_on(room, Piece::Chest);
    self.bedside_rug(room);

    let headroom = self.plan.headroom(room.storey);
    let cloth = self.pick(&BLANKETS, BLANKETS[0]);

    for wall in [WallSide::East, WallSide::West, WallSide::South] {
      let (from, to) = Self::wall_span(room, wall);

      if self.against(
        hanging(cloth, headroom),
        room,
        wall,
        f64::midpoint(from, to),
      ) {
        break;
      }
    }

    self.sconces(room, 6.0);
  }

  /// A garret: pallets with their heads to the low side walls, and the rest given to
  /// what a house keeps under its roof: chests, sacks, crates, a barrel. Nothing tall
  /// stands here: the roof comes down to the walls.
  pub(super) fn garret(&mut self, room: &Room) {
    let low = match self.plan.roof.form {
      RoofForm::Gable {
        ridge: RidgeAxis::AlongZ,
        ..
      } => [WallSide::West, WallSide::East],
      _ => [WallSide::North, WallSide::South],
    };
    let sleepers = whole(room.width() * room.depth() / GARRET_FLOOR_EACH).max(1);

    for at in 0..sleepers {
      let Some(&wall) = low.get(at % low.len()) else {
        continue;
      };
      let (from, to) = Self::wall_span(room, wall);
      let along =
        from + (to - from).signum() * (PALLET_FROM_CORNER + PALLET_SPACING * real(at / low.len()));
      let blanket = self.pick(&BLANKETS, BLANKETS[0]);

      self.against(pallet(blanket), room, wall, along);
    }

    let goods = self.shuffled(&[
      Piece::Chest,
      Piece::Sack,
      packing_crate(),
      Piece::Barrel,
      Piece::Sack,
      small_box(),
      Piece::Chest,
      packing_crate(),
      Piece::Sack,
      Piece::Sack,
      Piece::Chest,
      small_box(),
    ]);

    // The stores go at the far ends of the walls from the pallets.
    for &wall in &low {
      let (from, to) = Self::wall_span(room, wall);

      self.row(room, wall, (to, from), &goods);
    }

    // And along the end walls, where the roof is highest.
    self.round_walls(room, low[0].opposite(), &goods);

    self.sconces(room, 2.0 * (room.width() + room.depth()));
  }
}
