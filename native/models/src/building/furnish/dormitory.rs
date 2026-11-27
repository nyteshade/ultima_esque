//! A barracks dormitory, a guard room and a portcullis chamber.

use crate::furniture::Piece;
use crate::number::{real, whole};

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use super::palette::GREY_BLANKET;
use super::pieces::{bed, packing_crate, small_box, weapon_rack};

/// Spacing of the cots along each wall, in metres. Same value as in
/// `renderer/interiors/rooms/barracks.js`, less: 2.6 there, for cots a quarter wider
/// than a real one. A cot and a way between to make it.
const COT_SPACING: f64 = 1.7;

/// How far from the end walls the rows of cots keep, in metres.
const COT_MARGIN: f64 = 0.9;

/// How far beyond a cot's foot the middle of its chest stands, in metres.
const CHEST_BEYOND: f64 = 0.4;

/// Length and width of the mess table, in metres. Same value as in barracks.js, with
/// the width brought to a trestle board's.
const MESS_TABLE: (f64, f64) = (2.8, 0.9);

/// Length and width of a guard room's table, in metres.
const GUARD_TABLE: (f64, f64) = (1.8, 0.8);

impl Furnisher {
  /// A dormitory: a row of cots down each side wall, heads to the wall, a chest at
  /// the foot of each; the mess tables down the middle; weapon racks either side of the
  /// hearth and a settle by it; kit along the end wall.
  pub(super) fn dormitory(&mut self, room: &Room, hearth: Option<(WallSide, f64)>) {
    let storey = room.storey;
    let (middle_x, middle_z) = room.middle();
    let run = room.depth() - COT_MARGIN * 2.0;
    let cots = whole(run / COT_SPACING).max(1);
    let cot = bed(GREY_BLANKET);
    let length = cot.extent().half_depth * 2.0;

    for at in 0..cots {
      let z = room.north + COT_MARGIN + run * (real(at) + 0.5) / real(cots);

      for wall in [WallSide::West, WallSide::East] {
        // Bunks down one side, cots down the other: a garrison grows faster than its
        // barracks.
        let cot = if wall == WallSide::East {
          Piece::BunkBed {
            blanket: GREY_BLANKET,
          }
        } else {
          cot
        };

        // Under a window too low for a bunk, a cot.
        if self.against(cot, room, wall, z) || self.against(bed(GREY_BLANKET), room, wall, z) {
          let foot = Self::before(room, wall, z, length + CHEST_BEYOND);

          self.facing(Piece::Chest, storey, foot, wall.opposite());
        }
      }
    }

    if let Some(hearth) = hearth {
      self.hearthside(room, hearth, true);

      for side in [-1.0, 1.0] {
        self.against(weapon_rack(), room, hearth.0, hearth.1 + side * 2.4);
      }
    }

    self.table_grid(
      storey,
      (
        middle_x - 1.3,
        middle_x + 1.3,
        middle_z - room.depth() / 4.0,
        room.south - 1.6,
      ),
      (2.6, MESS_TABLE.0 + 1.0),
      MESS_TABLE,
      true,
    );
    self.round_walls(
      room,
      WallSide::South,
      &[
        weapon_rack(),
        Piece::Shelves,
        packing_crate(),
        Piece::Barrel,
      ],
    );
    self.sconces(room, 5.0);
  }

  /// A guard room: racks of arms, a table and benches, a brazier, a chest and a bench
  /// for the watch.
  pub(super) fn guard_room(&mut self, room: &Room) {
    let storey = room.storey;
    let (middle_x, middle_z) = room.middle();
    let wide = room.width() >= room.depth();
    let aside = if wide {
      (room.width() / 4.0, 0.0)
    } else {
      (0.0, room.depth() / 4.0)
    };
    let goods = self.shuffled(&[
      weapon_rack(),
      Piece::BunkBed {
        blanket: GREY_BLANKET,
      },
      Piece::Bench { width: 1.6 },
      Piece::ArmourStand,
      Piece::Chest,
      weapon_rack(),
      small_box(),
      Piece::Bench { width: 1.6 },
      Piece::Barrel,
    ]);

    self.table_set(
      storey,
      (middle_x + aside.0, middle_z + aside.1),
      GUARD_TABLE,
      !wide,
    );
    self.stand(
      Piece::Brazier,
      storey,
      middle_x - aside.0,
      middle_z - aside.1,
      0.0,
    );
    // A large guard room has wall for the same again.
    let goods = [goods.clone(), goods].concat();

    self.round_walls(room, WallSide::North, &goods);
    self.must_have(
      room,
      WallSide::South,
      Piece::CoatPegs {
        width: 1.6,
        cloak: GREY_BLANKET,
      },
    );
    self.sconces(room, 5.0);
  }

  /// The chamber a portcullis is wound up from: spare bolts and quarrels in boxes, an
  /// arms rack, a brazier for the watch. The windlass itself stands over the gate.
  pub(super) fn windlass_room(&mut self, room: &Room) {
    let (x, z) = room.middle();

    // The windlass stands over the gate, which is east of the middle.
    self.somewhere(room, &[(x + room.width() / 8.0, z)], Piece::Windlass, 0.0);
    self.stand(Piece::Brazier, room.storey, x - room.width() / 3.0, z, 0.0);
    self.round_walls(
      room,
      WallSide::East,
      &[packing_crate(), weapon_rack(), Piece::Chest, small_box()],
    );
    self.sconces(room, 5.0);
  }
}
