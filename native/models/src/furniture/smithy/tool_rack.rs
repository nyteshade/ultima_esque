//! A smith's rack of hammers and tongs on a wall.

use crate::math::Vec3;

use super::super::extent::{Extent, Standing};
use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, pale_wood};

/// Width of the rack, in metres.
const WIDTH: f64 = 1.2;

/// Height of the rack's rail above the floor, in metres: 1.55, a lift of the hand.
const HEIGHT: f64 = 1.55;

/// The board on the wall: its height and thickness, in metres.
const BOARD: (f64, f64) = (0.16, 0.03);

/// The iron rail the tools hang over, held off the board: its half-thickness and how
/// far it stands out, in metres.
const RAIL: (f64, f64) = (0.007, 0.05);

/// Sides of the rail and the tongs: forged square stock, at every level.
const BAR_SIDES: usize = 4;

/// The hammers: where each hangs, in metres east of the middle, with its head's
/// length and height. A sledge, a hand hammer and a cross-peen.
const HAMMERS: [(f64, f64, f64); 3] = [
  (-0.45, 0.17, 0.06),
  (-0.22, 0.12, 0.04),
  (-0.04, 0.1, 0.032),
];

/// Length of a hammer's handle for each metre of its head's length: a two-pound head
/// four and a half inches long has a fourteen-inch handle.
const HANDLE_PER_HEAD: f64 = 3.2;

/// Radius of a hammer's handle, in metres.
const HANDLE: f64 = 0.013;

/// Sides of a handle up close.
const HANDLE_SIDES: usize = 8;

/// The tongs: where each pair hangs, in metres east of the middle, and its length.
const TONGS: [(f64, f64); 3] = [(0.18, 0.55), (0.34, 0.48), (0.5, 0.6)];

/// How far apart a pair of tongs' reins hang at their ends, in metres.
const REINS: f64 = 0.05;

/// Depth of the room the rack takes off the wall, in metres.
const DEPTH: f64 = 0.1;

/// The room a tool rack takes.
pub(in crate::furniture) fn tool_rack_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, HEIGHT + BOARD.0 / 2.0).standing(Standing::Wall)
}

/// A rack on the wall to the north: a board carrying an iron rail, with three hammers
/// hung by their heads and three pairs of tongs hung by their jaws.
pub(in crate::furniture) fn tool_rack(kit: &mut Kit) {
  let wall = -DEPTH / 2.0;
  let rail_z = wall + BOARD.1 + RAIL.1;

  kit.worn(
    &dark_wood(),
    [WIDTH, BOARD.0, BOARD.1],
    Vec3::new(0.0, HEIGHT - BOARD.0 / 2.0, wall + BOARD.1 / 2.0),
  );

  if kit.is_stand_in() {
    return;
  }

  for (x, head, tall) in HAMMERS {
    let handle = (head * HANDLE_PER_HEAD).max(HEIGHT / 4.0);

    // A hammer hangs head up, its head resting on the rail.
    kit.block(
      &iron(),
      [head, tall, tall],
      Vec3::new(x, HEIGHT + RAIL.0, rail_z - tall / 2.0 + RAIL.0),
    );
    kit.bar(
      &pale_wood(),
      Vec3::new(x, HEIGHT - handle, rail_z - HANDLE),
      Vec3::new(x, HEIGHT + RAIL.0 + tall / 2.0, rail_z - HANDLE),
      HANDLE,
      HANDLE_SIDES,
    );
  }

  for (x, length) in TONGS {
    for side in [-1.0, 1.0] {
      kit.bar(
        &iron(),
        Vec3::new(x, HEIGHT + RAIL.0 * 2.0, rail_z + RAIL.0 * 2.0),
        Vec3::new(
          x + side * REINS / 2.0,
          HEIGHT - length,
          rail_z + RAIL.0 * 2.0,
        ),
        RAIL.0,
        BAR_SIDES,
      );
    }
  }

  kit.bar(
    &iron(),
    Vec3::new(-WIDTH / 2.0 + RAIL.0, HEIGHT, rail_z),
    Vec3::new(WIDTH / 2.0 - RAIL.0, HEIGHT, rail_z),
    RAIL.0,
    BAR_SIDES,
  );

  for side in [-1.0, 1.0] {
    kit.bar(
      &iron(),
      Vec3::new(side * (WIDTH / 2.0 - RAIL.0 * 2.0), HEIGHT, wall + BOARD.1),
      Vec3::new(side * (WIDTH / 2.0 - RAIL.0 * 2.0), HEIGHT, rail_z),
      RAIL.0,
      BAR_SIDES,
    );
  }
}
