//! A lord's great hall.

use crate::furniture::Piece;
use crate::number::{real, whole};

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use std::f64::consts::FRAC_PI_2;

use super::palette::{GOLD, KEEP_BLUE};
use super::pieces::{chair, chandelier, cupboard, hanging};

/// Where the two rows of pillars stand, as a share of the hall's width either side of
/// its middle line: aisles a third the width of the nave, as an aisled hall has.
const PILLAR_ROW: f64 = 0.33;

/// Spacing of the pillars along the hall, in metres: a bay of an aisled hall.
const PILLAR_SPACING: f64 = 4.5;

/// Radius of the pillars, in metres. Same value as in
/// `renderer/interiors/rooms/great-hall.js`.
const PILLAR_RADIUS: f64 = 0.4;

/// Length and width of the high table, in metres: the lord's board across the dais
/// end, for seven on one side.
const HIGH_TABLE: (f64, f64) = (5.0, 0.9);

/// Depth of the dais, in metres from the end wall: the chairs behind the table, the
/// table, and its front step.
const DAIS_DEPTH: f64 = 2.4;

/// How far the dais runs beyond each end of the high table, in metres: its end step
/// and room for a server to pass.
const DAIS_BEYOND: f64 = 0.9;

/// How far toward the hall from the dais's middle the high table's middle stands, in
/// metres: the chairs have the back of the deck.
const TABLE_ON_DAIS: f64 = 0.35;

/// Spacing of the chairs behind the high table, in metres.
const CHAIR_SPACING: f64 = 1.1;

/// Length and width of the long tables down the hall, in metres. Same length as in
/// great-hall.js: 4.5.
const LONG_TABLE: f64 = 4.0;

/// The floor each long table is given along the hall, in metres.
const TABLE_BAY: f64 = 4.9;

/// How far either side of the hall's middle line the two rows of long tables stand,
/// in metres: a way down the middle for the servers.
const TABLE_ROW: f64 = 1.5;

/// How far apart hangings are tried along a long wall, in metres: closer than the
/// windows, so every pier wide enough gets one.
const HANGING_SPACING: f64 = 1.35;

/// How far before the high table the long tables start, in metres.
const BEFORE_DAIS: f64 = 2.6;

impl Furnisher {
  /// A great hall: the dais across the west end with the high table on it, the lord's
  /// chairs behind that and banners over them, two rows of long tables and benches down the hall
  /// between two rows of pillars, the hearth on the back wall with hangings either
  /// side, benches and chests down the aisles, a cupboard for the plate.
  pub(super) fn great_hall(&mut self, room: &Room, hearth: Option<(WallSide, f64)>) {
    let storey = room.storey;
    let (_, middle_z) = room.middle();
    // The dais stands against the end wall, and on it the high table, its diners along
    // its west side facing down the hall.
    let dais = Piece::Dais {
      width: HIGH_TABLE.0 + DAIS_BEYOND * 2.0,
      depth: DAIS_DEPTH,
    };
    let raised = dais.extent().height;
    let high_x = room.west + DAIS_DEPTH / 2.0 + TABLE_ON_DAIS;
    let table = Piece::HighTable {
      width: HIGH_TABLE.0,
    };

    self.against(dais, room, WallSide::West, middle_z);

    if self.stand_lifted(table, storey, (high_x, middle_z), FRAC_PI_2, raised)
      && let Some(stood) = self.last()
    {
      for at in -2..=2 {
        let along = f64::from(at) * CHAIR_SPACING;

        self.stand_lifted(
          chair(),
          storey,
          (high_x - HIGH_TABLE.1 / 2.0 - 0.35, middle_z + along),
          FRAC_PI_2,
          raised,
        );
        self.on(&stood, Piece::Tableware, (along, 0.0));
      }

      for along in [-0.55, 0.55] {
        self.on(&stood, Piece::Candle, (along, 0.0));
      }

      for side in [-1.0, 1.0] {
        self.stand(
          Piece::CandleStand,
          storey,
          high_x,
          middle_z + side * (HIGH_TABLE.0 / 2.0 + DAIS_BEYOND + 0.35),
          0.0,
        );
      }
    }

    for (along, color) in [(-2.2, KEEP_BLUE), (0.0, GOLD), (2.2, KEEP_BLUE)] {
      self.against(
        Piece::Banner { color },
        room,
        WallSide::West,
        middle_z + along,
      );
    }

    let pillar = Piece::Pillar {
      height: self.plan.headroom(storey),
      radius: PILLAR_RADIUS,
    };
    let first = high_x + BEFORE_DAIS;
    let pillars = whole((room.east - first) / PILLAR_SPACING).max(1);

    for at in 0..pillars {
      let x = first + (room.east - first) * (real(at) + 0.5) / real(pillars);

      for side in [-1.0, 1.0] {
        self.stand(
          pillar,
          storey,
          x,
          middle_z + side * room.depth() * PILLAR_ROW,
          0.0,
        );
      }
    }

    let tables = whole((room.east - 1.4 - first) / TABLE_BAY).max(1);

    for at in 0..tables {
      let x = first + (room.east - 1.4 - first) * (real(at) + 0.5) / real(tables);

      for side in [-1.0, 1.0] {
        self.table_set_of(
          storey,
          (x, middle_z + side * TABLE_ROW),
          Piece::LongTable { length: LONG_TABLE },
          false,
        );
      }

      if let Some((wheel, lift)) = chandelier(self.plan.headroom(storey)) {
        self.stand_lifted(wheel, storey, (x, middle_z), 0.0, lift);
      }
    }

    if let Some((wall, along)) = hearth {
      let headroom = self.plan.headroom(storey);

      for side in [-1.0, 1.0] {
        self.against(hanging(KEEP_BLUE, headroom), room, wall, along + side * 3.0);
        self.against(hanging(GOLD, headroom), room, wall, along + side * 6.5);
      }
    }

    // Hangings down the long front wall, wherever a pier between two windows has room.
    let hung = whole(room.width() / HANGING_SPACING).max(1);

    for at in 0..hung {
      let x = room.west + room.width() * (real(at) + 0.5) / real(hung);
      let color = if at % 2 == 0 { KEEP_BLUE } else { GOLD };

      self.against(
        hanging(color, self.plan.headroom(storey)),
        room,
        WallSide::South,
        x,
      );
    }

    let aisles = self.shuffled(&[
      Piece::Bench { width: 2.2 },
      Piece::Chest,
      Piece::ArmourStand,
      Piece::Bench { width: 2.2 },
      cupboard(),
      Piece::Bench { width: 2.2 },
      Piece::Chest,
      Piece::Bench { width: 2.2 },
      Piece::Barrel,
    ]);

    self.round_walls(room, WallSide::North, &aisles);
    self.sconces(room, 4.5);
  }
}
