//! A settle: a bench with a high boarded back and boarded ends.

use crate::math::Vec3;

use super::super::across::Across;
use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, wood};
use super::super::piece::Piece;
use super::super::piece_extent::SEAT_HEIGHT;

/// Depth of a settle from its back to the front of its seat, in metres: a 0.42 m seat
/// (the length of a thigh less the knee) and the back's boards.
const DEPTH: f64 = 0.48;

/// Height of a settle's back, in metres: surviving late-medieval settles stand 1.4 to
/// 1.7 m, high enough to keep a draught off a sitter's neck.
const HEIGHT: f64 = 1.5;

/// Thickness of the end boards and the seat, in metres: inch-and-a-quarter oak.
const BOARD: f64 = 0.032;

/// Thickness of the back's boards and the apron, in metres: three-quarter-inch.
const THIN_BOARD: f64 = 0.02;

/// Width of one board of the back and the seat, in metres: an eight-inch board.
const BOARD_WIDTH: f64 = 0.2;

/// Height of the ends where the arm rests on them, in metres: an elbow's height above
/// the seat, 0.22 m.
const ARM_HEIGHT: f64 = SEAT_HEIGHT + 0.22;

/// Side of the two back posts, in metres.
const POST: f64 = 0.06;

/// The cap rail along the top of the back: its height and depth, in metres.
const CAP: (f64, f64) = (0.05, 0.08);

/// The arm on top of each end: its width and height, in metres.
const ARM: (f64, f64) = (0.07, 0.03);

/// Height of the apron under the front of the seat, in metres.
const APRON: f64 = 0.1;

/// How far above the floor the back's boards start, in metres: clear of a wet floor.
const BACK_FOOT: f64 = 0.1;

/// The room a settle `width` metres long takes.
pub(in crate::furniture) fn settle_extent(width: f64) -> Extent {
  Extent::floor(width, DEPTH, HEIGHT)
}

/// A settle `width` metres long with its back to the north: boarded ends that rise to
/// arms, a plank seat, a back of upright boards between two posts, and a cap rail.
pub(in crate::furniture) fn settle(kit: &mut Kit, piece: &Piece, width: f64) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  let back_z = -DEPTH / 2.0;
  let inner = width - BOARD * 2.0;

  for side in [-1.0, 1.0] {
    let x = side * (width - BOARD) / 2.0;

    kit.worn(
      &dark_wood(),
      [BOARD, ARM_HEIGHT, DEPTH - POST],
      Vec3::new(x, 0.0, POST / 2.0),
    );
    kit.worn(
      &dark_wood(),
      [POST, HEIGHT - CAP.0, POST],
      Vec3::new(side * (width - POST) / 2.0, 0.0, back_z + POST / 2.0),
    );
    kit.worn(
      &dark_wood(),
      [ARM.0, ARM.1, DEPTH - POST],
      Vec3::new(side * (width - ARM.0) / 2.0, ARM_HEIGHT, POST / 2.0),
    );
  }

  kit.planks(
    &wood(),
    [width - POST * 2.0, HEIGHT - CAP.0 - BACK_FOOT, THIN_BOARD],
    Vec3::new(0.0, BACK_FOOT, back_z + POST / 2.0),
    Across::X,
    BOARD_WIDTH,
  );
  kit.worn(
    &dark_wood(),
    [width, CAP.0, CAP.1],
    Vec3::new(0.0, HEIGHT - CAP.0, back_z + CAP.1 / 2.0),
  );
  kit.planks(
    &wood(),
    [inner, BOARD, DEPTH - POST],
    Vec3::new(0.0, SEAT_HEIGHT - BOARD, POST / 2.0),
    Across::Z,
    BOARD_WIDTH,
  );
  kit.worn(
    &dark_wood(),
    [inner, APRON, THIN_BOARD],
    Vec3::new(
      0.0,
      SEAT_HEIGHT - BOARD - APRON,
      DEPTH / 2.0 - THIN_BOARD * 1.5,
    ),
  );
}
