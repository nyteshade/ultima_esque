//! What stands about a hearth.

use crate::furniture::Piece;

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use super::pieces::settle;

/// How far out from its wall a hearth's breast stands, in metres. Same value as
/// `HEARTH_DEPTH` in `furniture/piece_extent.rs`.
pub(super) const HEARTH_OUT: f64 = 0.9;

/// Half the width a hearth is built to, in metres: half of `HEARTH_WIDTH` in
/// `kinds/draft.rs`.
const HEARTH_HALF: f64 = 0.9;

/// How far before the hearth's mouth a stool stands, in metres: near enough to tend
/// the pot, far enough not to scorch.
const STOOL_OUT: f64 = 0.8;

/// How far to one side of the hearth's middle a stool or the end of a settle stands,
/// in metres: clear of the mouth, beside the apron.
const BESIDE_MOUTH: f64 = 1.3;

/// How far out from the hearth's wall the middle of a settle stands, in metres: its
/// length runs out into the room from beside the breast.
const SETTLE_OUT: f64 = 1.9;

impl Furnisher {
  /// Stands what a hearth gathers: a stool to one side of the fire and, for a great
  /// hearth, a settle at right angles to it on the other, facing across the fire; the
  /// fire irons and the stack of logs against the wall either side of the breast.
  /// `hearth` is the wall the hearth is on and its place along it.
  pub(super) fn hearthside(&mut self, room: &Room, hearth: (WallSide, f64), great: bool) {
    let (wall, along) = hearth;
    let side = if self.chance(0.5) { 1.0 } else { -1.0 };
    let stool = Self::before(room, wall, along + side * 0.6, HEARTH_OUT + STOOL_OUT);

    self.stand(Piece::Stool, room.storey, stool.0, stool.1, 0.0);

    if great {
      let at = Self::before(room, wall, along - side * BESIDE_MOUTH, SETTLE_OUT);
      // The settle faces along the wall, toward the fire's side of the room.
      let toward = match (wall.runs_along_x(), side > 0.0) {
        (true, true) => WallSide::East,
        (true, false) => WallSide::West,
        (false, true) => WallSide::South,
        (false, false) => WallSide::North,
      };

      self.facing(settle(), room.storey, at, toward);
    }

    // The irons lean on the wall one side of the breast, the logs are stacked the other.
    for (piece, way) in [(Piece::FireTools, side), (Piece::Firewood, -side)] {
      let beside = HEARTH_HALF + piece.extent().half_width + 0.1;

      self.against(piece, room, wall, along + way * beside);
    }
  }
}
