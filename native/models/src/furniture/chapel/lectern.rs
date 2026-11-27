//! A lectern: a sloped desk on a turned shaft, with a book open on it.

use crate::math::{Frame, Vec3};

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, linen, plain, wood};
use super::super::piece::Piece;

/// Side of the lectern's foot, in metres.
const FOOT: f64 = 0.5;

/// Height of the lectern to the top of its desk, in metres: 1.4, with the book's lower
/// edge at 1.15 m, a standing reader's elbow.
const HEIGHT: f64 = 1.4;

/// The two steps of the foot: each (its side as a share of the foot's, its height in
/// metres).
const STEPS: [(f64, f64); 2] = [(1.0, 0.07), (0.7, 0.06)];

/// Radius of the shaft at its thickest, in metres.
const SHAFT: f64 = 0.07;

/// The shaft's outline, each (share of its radius, share of its height): a base
/// moulding, a long taper, a knop two thirds of the way up, and a cap under the desk.
const SHAFT_OUTLINE: [(f64, f64); 10] = [
  (1.0, 0.0),
  (1.0, 0.06),
  (0.7, 0.1),
  (0.6, 0.55),
  (0.95, 0.62),
  (0.95, 0.66),
  (0.55, 0.72),
  (0.5, 0.92),
  (0.9, 0.96),
  (0.9, 1.0),
];

/// Sides of the shaft: eight, as lectern shafts are worked, at every level that can
/// show them.
const SHAFT_SIDES: usize = 8;

/// The desk: its width, thickness and depth, in metres. Wide enough for a folio open.
const DESK: [f64; 3] = [0.5, 0.03, 0.42];

/// How steeply the desk slopes toward the reader, in radians: 35°.
const SLOPE: f64 = 0.61;

/// Height of the middle of the desk, in metres.
const DESK_HEIGHT: f64 = 1.24;

/// The book: its width, thickness and depth, in metres. A folio, open.
const BOOK: [f64; 3] = [0.42, 0.04, 0.3];

/// Colour of the book's leather binding.
const BINDING: [u8; 3] = [0x5a, 0x2f, 0x24];

/// Thickness of the open pages over the binding, in metres.
const PAGES: f64 = 0.014;

/// The room a lectern takes.
pub(in crate::furniture) fn lectern_extent() -> Extent {
  Extent::floor(FOOT, FOOT, HEIGHT)
}

/// A lectern whose reader stands to its south, facing north: a stepped foot, an
/// eight-sided shaft with a knop, and a sloped desk with a ledge and an open book.
pub(in crate::furniture) fn lectern(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  let mut foot = 0.0;

  for (share, height) in STEPS {
    kit.worn(
      &dark_wood(),
      [FOOT * share, height, FOOT * share],
      Vec3::Y * foot,
    );
    foot += height;
  }

  kit.turned_to(
    &dark_wood(),
    &SHAFT_OUTLINE,
    (SHAFT, DESK_HEIGHT - foot),
    SHAFT_SIDES,
    Vec3::Y * foot,
  );

  // The desk tips its upper edge away from the reader, to the north.
  let slope = Frame::IDENTITY
    .moved(Vec3::Y * (-DESK[1] / 2.0))
    .turned_about(Vec3::X, SLOPE)
    .moved(Vec3::Y * DESK_HEIGHT);

  kit.within(&slope, |kit| {
    kit.worn(&wood(), DESK, Vec3::ZERO);
    kit.worn(
      &dark_wood(),
      [DESK[0], DESK[1], DESK[1]],
      Vec3::new(0.0, DESK[1], (DESK[2] - DESK[1]) / 2.0),
    );

    if kit.shows(BOOK[0] / 2.0) {
      let at = Vec3::new(0.0, DESK[1], (DESK[2] - BOOK[2]) / 2.0 - DESK[1]);

      kit.worn(&plain(BINDING), BOOK, at);

      for side in [-1.0, 1.0] {
        kit.block(
          &linen(),
          [BOOK[0] / 2.0 - PAGES, PAGES, BOOK[2] - PAGES * 2.0],
          at + Vec3::new(side * BOOK[0] / 4.0, BOOK[1], 0.0),
        );
      }
    }
  });
}
