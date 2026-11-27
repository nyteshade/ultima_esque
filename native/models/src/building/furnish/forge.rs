//! A smith's work bay.

use crate::furniture::Piece;

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use super::pieces::{anvil, packing_crate, quench_trough, sacks, tool_rack, tub, work_table};

/// How far before the forge's front the anvil's middle stands, in metres: one step and
/// a turn from the fire, so the iron is struck while it is hot.
const ANVIL_OUT: f64 = 1.3;

impl Furnisher {
  /// A work bay: the forge under its hood with the bellows beside it blowing into the
  /// fire, the anvil a step before it, the quench trough and the coal at the forge's
  /// other side, the rack of hammers and tongs on the wall, the bench, the water tub
  /// and the stock round the walls.
  pub(super) fn forge(&mut self, room: &Room, hearth: Option<(WallSide, f64)>) {
    let (wall, along) = hearth.unwrap_or((WallSide::North, room.middle().0));
    let forge = Piece::Forge {
      height: self.plan.headroom(room.storey),
    }
    .extent();
    let at = Self::before(room, wall, along - 0.3, forge.half_depth * 2.0 + ANVIL_OUT);
    let (from, to) = Self::wall_span(room, wall);
    let onward = (to - from).signum();

    self.stand(anvil(), room.storey, at.0, at.1, wall.facing());
    // Onward along the wall the bellows' nozzle points back at the fire.
    self.row(
      room,
      wall,
      (along + onward * (forge.half_width + 0.1), to),
      &[Piece::Bellows, tool_rack(), sacks()],
    );
    self.row(
      room,
      wall,
      (along - onward * (forge.half_width + 0.1), from),
      &[quench_trough(), sacks(), tool_rack()],
    );
    self.round_walls(
      room,
      wall.opposite(),
      &[
        work_table(),
        tub(),
        Piece::Shelves,
        packing_crate(),
        Piece::Barrel,
        Piece::Bench { width: 1.4 },
        Piece::Chest,
        sacks(),
        tub(),
      ],
    );
    self.sconces(room, 6.0);
  }
}
