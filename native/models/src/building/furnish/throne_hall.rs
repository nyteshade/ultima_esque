//! A throne hall, and the antechambers inside its door.

use crate::furniture::Piece;
use crate::number::{real, whole};

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use super::palette::{CITADEL_RED, GOLD};
use super::pieces::{chandelier, packing_crate, weapon_rack};

/// How far either side of the hall's middle line the two rows of pillars stand, as a
/// share of its width: a nave twice the width of each aisle.
const PILLAR_ROW: f64 = 0.27;

/// Spacing of the pillars along the hall, in metres. Same value as in
/// `renderer/interiors/rooms/throne-hall.js`, near enough: 4 there.
const PILLAR_SPACING: f64 = 4.5;

/// Radius of the pillars, in metres. Same value as in throne-hall.js.
const PILLAR_RADIUS: f64 = 0.5;

/// Width of the carpet from the door to the throne, in metres. Same value as the
/// runner in `renderer/interiors/rooms/great-hall.js`.
const CARPET: f64 = 3.0;

/// How far short of the throne's wall and of the door's end the carpet stops, in
/// metres: at the foot of the dais.
const CARPET_ENDS: (f64, f64) = (2.0, 0.4);

/// How far either side of the middle line the braziers stand, in metres: at the
/// carpet's edges.
const BRAZIER_ASIDE: f64 = 2.3;

/// How far apart the banners hang down the side walls, in metres: one to a bay.
const BANNER_SPACING: f64 = 4.5;

impl Furnisher {
  /// A throne hall: the throne on its dais against the far wall under banners of the
  /// livery and of gold, a carpet up the middle to it from the door, an aisle of pillars
  /// either side, braziers along the carpet, banners down the walls between the
  /// windows, racks of the guard's arms by the throne and by the door, benches down the
  /// aisles for those who wait.
  pub(super) fn throne_hall(&mut self, room: &Room) {
    let storey = room.storey;
    let (middle_x, _) = room.middle();
    let pillar = Piece::Pillar {
      height: self.plan.headroom(storey),
      radius: PILLAR_RADIUS,
    };
    let bays = whole(room.depth() / PILLAR_SPACING).max(1);

    self.against(
      Piece::Throne { color: CITADEL_RED },
      room,
      WallSide::North,
      middle_x,
    );
    self.stand(
      Piece::Rug {
        width: CARPET,
        depth: room.depth() - CARPET_ENDS.0 - CARPET_ENDS.1,
        color: CITADEL_RED,
      },
      storey,
      middle_x,
      f64::midpoint(room.north + CARPET_ENDS.0, room.south - CARPET_ENDS.1),
      0.0,
    );

    for at in 0..bays {
      let z = room.north + room.depth() * (real(at) + 0.5) / real(bays);

      for side in [-1.0, 1.0] {
        self.stand(
          pillar,
          storey,
          middle_x + side * room.width() * PILLAR_ROW,
          z,
          0.0,
        );

        if at % 2 == 1
          && side > 0.0
          && let Some((wheel, lift)) = chandelier(self.plan.headroom(storey))
        {
          self.stand_lifted(wheel, storey, (middle_x, z), 0.0, lift);
        }

        if at % 2 == 0 {
          self.stand(
            Piece::Brazier,
            storey,
            middle_x + side * BRAZIER_ASIDE,
            z + PILLAR_SPACING / 2.0,
            0.0,
          );
        }
      }
    }

    for (aside, color) in [(1.9, GOLD), (3.4, CITADEL_RED)] {
      for side in [-1.0, 1.0] {
        self.against(
          Piece::Banner { color },
          room,
          WallSide::North,
          middle_x + side * aside,
        );
      }
    }

    for wall in [WallSide::West, WallSide::East] {
      let hung = whole(room.depth() / BANNER_SPACING).max(1);

      for at in 0..hung {
        let z = room.north + room.depth() * (real(at) + 0.5) / real(hung);
        let color = if at % 2 == 0 { CITADEL_RED } else { GOLD };

        self.against(Piece::Banner { color }, room, wall, z);
      }
    }

    for side in [-1.0, 1.0] {
      let x = middle_x + side * (room.width() / 2.0 - 2.4);

      self.against(weapon_rack(), room, WallSide::North, x);
      self.against(weapon_rack(), room, WallSide::South, x);
      self.against(Piece::ArmourStand, room, WallSide::North, x - side * 1.6);
      self.against(Piece::ArmourStand, room, WallSide::South, x - side * 1.6);
    }

    let aisles = [Piece::Bench { width: 2.4 }; 12];

    self.row(
      room,
      WallSide::West,
      Self::wall_span(room, WallSide::West),
      &aisles,
    );
    self.row(
      room,
      WallSide::East,
      Self::wall_span(room, WallSide::East),
      &aisles,
    );
    self.sconces(room, 6.0);
  }

  /// An antechamber: the guard's arms rack, benches for those who wait, a table and
  /// stools, a chest.
  pub(super) fn antechamber(&mut self, room: &Room) {
    let (x, z) = room.middle();
    let goods = self.shuffled(&[
      Piece::ArmourStand,
      weapon_rack(),
      Piece::Bench { width: 1.8 },
      Piece::Chest,
      Piece::Bench { width: 1.8 },
      packing_crate(),
    ]);

    self.table_set(room.storey, (x, z), (1.5, 0.8), false);
    self.round_walls(room, WallSide::South, &goods);
    self.sconces(room, 5.0);
  }
}
