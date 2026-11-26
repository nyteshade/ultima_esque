//! A lord's great hall and a throne hall.

use crate::furniture::Piece;
use crate::number::{real, whole};

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use super::palette::{CITADEL_RED, GOLD, KEEP_BLUE};

/// Where the two rows of pillars stand, as a share of the room's width either side of
/// its middle. Same proportion as in `renderer/interiors/rooms/great-hall.js`: 5.5 m
/// either side in an 18 m hall.
const PILLAR_ROW: f64 = 0.3;

/// Spacing of the pillars along the hall, in metres. Same value as in
/// `renderer/interiors/rooms/throne-hall.js`.
const PILLAR_SPACING: f64 = 4.0;

/// Radius of a great hall's pillars and of a throne hall's, in metres. Same values as
/// in great-hall.js and throne-hall.js.
const PILLAR_RADIUS: (f64, f64) = (0.4, 0.5);

/// Width of the runner from the door to the throne, in metres. Same value as in
/// great-hall.js.
const RUNNER_WIDTH: f64 = 3.0;

/// How far short of each end wall the runner stops, in metres.
const RUNNER_MARGIN: f64 = 2.5;

/// Length and width of a great hall's long tables, in metres. Same value as in
/// great-hall.js: 4.5 by 1.2.
const LONG_TABLE: (f64, f64) = (4.5, 1.2);

/// How far either side of the runner the braziers flank the throne, in metres. Same
/// value as in great-hall.js.
const BRAZIER_ASIDE: f64 = 1.8;

/// How far from the back wall the braziers stand, in metres.
const BRAZIER_FORWARD: f64 = 1.2;

/// Spacing of the sconces along the side walls, in metres. Same value as the pillar
/// rows they light.
const SCONCE_SPACING: f64 = 4.0;

impl Furnisher {
  /// A great hall: the throne on its dais against the middle of the back wall, a runner
  /// from the door to it, a row of pillars down each side, braziers flanking the
  /// throne, banners behind it, sconces down the side walls. A lord's hall also has a
  /// long table and bench either side of the runner; a throne hall (`royal`) keeps the
  /// floor clear and hangs gold beside its own colour.
  pub(super) fn great_hall(&mut self, room: &Room, royal: bool) {
    let storey = room.storey;
    let (middle_x, middle_z) = room.middle();
    let livery = if royal { CITADEL_RED } else { KEEP_BLUE };
    let pillar = Piece::Pillar {
      height: self.plan.headroom(storey),
      radius: if royal {
        PILLAR_RADIUS.1
      } else {
        PILLAR_RADIUS.0
      },
    };
    let row = room.width() * PILLAR_ROW;
    let pillars = whole((room.depth() - PILLAR_SPACING) / PILLAR_SPACING).max(1);

    self.against(
      Piece::Throne { color: livery },
      room,
      WallSide::North,
      middle_x,
    );
    self.stand(
      Piece::Rug {
        width: RUNNER_WIDTH,
        depth: room.depth() - RUNNER_MARGIN * 2.0,
        color: livery,
      },
      storey,
      middle_x,
      middle_z,
      0.0,
    );

    for at in 0..pillars {
      let z = middle_z + (real(at) - real(pillars - 1) / 2.0) * PILLAR_SPACING;

      for side in [-1.0, 1.0] {
        self.stand(pillar, storey, middle_x + side * row, z, 0.0);
      }
    }

    for side in [-1.0, 1.0] {
      self.stand(
        Piece::Brazier,
        storey,
        middle_x + side * BRAZIER_ASIDE,
        room.north + BRAZIER_FORWARD,
        0.0,
      );
      self.against(
        Piece::Banner { color: livery },
        room,
        WallSide::North,
        middle_x + side * row * 0.6,
      );

      if royal {
        self.against(
          Piece::Banner { color: GOLD },
          room,
          WallSide::North,
          middle_x + side * row * 0.3,
        );
      } else {
        self.table_set(
          storey,
          (middle_x + side * row * 0.52, middle_z - 1.0),
          LONG_TABLE,
          true,
        );
      }
    }

    let sconces = whole(room.depth() / SCONCE_SPACING).max(1);

    for at in 0..sconces {
      let z = room.north + room.depth() * (real(at) + 0.5) / real(sconces);

      self.against(Piece::Sconce { lit: at % 2 == 0 }, room, WallSide::West, z);
      self.against(Piece::Sconce { lit: at % 2 == 1 }, room, WallSide::East, z);
    }
  }
}
