//! A pew: a church bench with a back and tall shaped ends.

use crate::math::Vec3;

use super::super::across::Across;
use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, wood};
use super::super::piece::Piece;
use super::super::piece_extent::SEAT_HEIGHT;

/// Depth of a pew, in metres: a 0.36 m seat, its raked back and the book ledge behind.
const DEPTH: f64 = 0.5;

/// Height of a pew's back, in metres: 0.9, to the shoulder blades, as fifteenth-century
/// benching is.
const BACK: f64 = 0.9;

/// Height of a bench end to the top of its poppy head, in metres: surviving ends stand
/// 1.0 to 1.3 m.
const HEIGHT: f64 = 1.15;

/// Thickness of a bench end, in metres: two-inch oak, thick enough to carve.
const END: f64 = 0.05;

/// Thickness of the seat and the back's boards, in metres.
const BOARD: f64 = 0.03;

/// Width of one board of the back, in metres.
const BOARD_WIDTH: f64 = 0.22;

/// The poppy head on each end: its radius and its height, in metres.
const POPPY: (f64, f64) = (0.07, 0.2);

/// The poppy head's outline, each (share of its radius, share of its height): a neck,
/// the swelling bud and its point.
const POPPY_OUTLINE: [(f64, f64); 6] = [
  (0.35, 0.0),
  (0.3, 0.15),
  (1.0, 0.5),
  (0.8, 0.75),
  (0.3, 0.93),
  (0.0, 1.0),
];

/// Sides of a poppy head up close.
const POPPY_SIDES: usize = 12;

/// The ledge for books along the back of the pew, for those behind: its depth and
/// thickness, in metres.
const LEDGE: (f64, f64) = (0.1, 0.022);

/// The room a pew `width` metres long takes.
pub(in crate::furniture) fn pew_extent(width: f64) -> Extent {
  Extent::floor(width, DEPTH, HEIGHT)
}

/// A pew `width` metres long, its sitters facing south: two thick ends rising to
/// poppy heads, a plank seat, a boarded back with a capping, and a book ledge behind.
pub(in crate::furniture) fn pew(kit: &mut Kit, piece: &Piece, width: f64) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  let inner = width - END * 2.0;
  let back_z = -DEPTH / 2.0 + LEDGE.0;

  for side in [-1.0, 1.0] {
    let x = side * (width - END) / 2.0;

    kit.worn(
      &dark_wood(),
      [END, HEIGHT - POPPY.1, DEPTH - LEDGE.0],
      Vec3::new(x, 0.0, LEDGE.0 / 2.0),
    );

    // The poppy head is as thick as the end it is carved from: a turning pressed flat.
    kit.within(
      &crate::math::Frame::IDENTITY
        .scaled(Vec3::new(END / 2.0 / POPPY.0, 1.0, 1.0))
        .moved(Vec3::new(x, HEIGHT - POPPY.1, 0.0)),
      |kit| kit.spindle(&dark_wood(), &POPPY_OUTLINE, POPPY, POPPY_SIDES, Vec3::ZERO),
    );
  }

  kit.worn(
    &wood(),
    [inner, BOARD, DEPTH - LEDGE.0 - BOARD],
    Vec3::new(0.0, SEAT_HEIGHT - BOARD, (LEDGE.0 + BOARD) / 2.0),
  );
  kit.planks(
    &wood(),
    [inner, BACK - BOARD * 2.0, BOARD],
    Vec3::new(0.0, BOARD, back_z + BOARD / 2.0),
    Across::X,
    BOARD_WIDTH,
  );
  kit.worn(
    &dark_wood(),
    [inner, BOARD, BOARD * 2.0],
    Vec3::new(0.0, BACK - BOARD, back_z + BOARD),
  );
  kit.worn(
    &dark_wood(),
    [inner, LEDGE.1, LEDGE.0],
    Vec3::new(0.0, BACK * LEDGE_AT, -DEPTH / 2.0 + LEDGE.0 / 2.0),
  );
  // The seat's bearer at the front.
  kit.worn(
    &dark_wood(),
    [inner, BOARD * 2.0, BOARD],
    Vec3::new(0.0, SEAT_HEIGHT - BOARD * 3.0, DEPTH / 2.0 - BOARD * 2.0),
  );
}

/// How far up the back the book ledge is fixed, as a share of the back's height.
const LEDGE_AT: f64 = 0.78;
