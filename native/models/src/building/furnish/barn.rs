//! A threshing barn.

use super::super::furnisher::Furnisher;
use super::super::room::Room;
use super::super::wall_side::WallSide;
use super::pieces::{grain_bin, packing_crate, sacks};

/// Half the width of the threshing floor between the cart doors, in metres: a cart's
/// width and room to swing a flail either side of it.
const THRESHING_HALF: f64 = 2.6;

/// Spacing of the heaps of hay and unthreshed sheaves in the west bays, in metres.
const HAY_SPACING: f64 = 1.95;

impl Furnisher {
  /// A barn: the threshing floor between the two cart doors kept clear; the bays west
  /// of it heaped with hay and sheaves; in the bays east of it the threshed grain, in
  /// bins and sacks along the walls.
  pub(super) fn barn(&mut self, room: &Room) {
    let (middle_x, _) = room.middle();
    let grain = [
      grain_bin(),
      sacks(),
      sacks(),
      grain_bin(),
      packing_crate(),
      sacks(),
      grain_bin(),
      sacks(),
    ];

    for (wall, span) in [
      (WallSide::North, (middle_x + THRESHING_HALF, room.east)),
      (WallSide::East, Self::wall_span(room, WallSide::East)),
      (WallSide::South, (room.east, middle_x + THRESHING_HALF)),
    ] {
      self.row(room, wall, span, &grain[..GRAIN_TO_A_WALL]);
    }

    self.hay(room, (room.west, middle_x - THRESHING_HALF), HAY_SPACING);
    self.sconces(room, 2.0 * (room.width() + room.depth()));
  }
}

/// How many bins and sacks stand along each wall of the grain bays at most.
const GRAIN_TO_A_WALL: usize = 8;
