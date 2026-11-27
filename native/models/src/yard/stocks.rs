//! The village stocks: two boards with holes for the ankles between two posts, and a
//! bench to sit the offender on.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};
use crate::number::real;

use crate::landmark::kit::{Kit, ROUND_SIDES, THIN_SIDES};
use crate::landmark::palette::{DARK_TIMBER, IRON, POST_BROWN, TIMBER};

/// Length of the boards between the posts, in metres: room for two offenders.
const SPAN: f64 = 1.7;

/// Side and height of the posts, in metres.
const POST: (f64, f64) = (0.18, 1.25);

/// Height and thickness of each of the two boards, in metres: 10 in oak planks, 2.5 in
/// thick.
const BOARD: (f64, f64) = (0.25, 0.065);

/// Height of the lower board's underside, in metres: the ankles are held at shin
/// height for someone sat on the bench.
const BOARD_AT: f64 = 0.28;

/// How many ankle holes the boards have, and a hole's radius in metres.
const HOLES: (usize, f64) = (4, 0.055);

/// The bench behind: its height, its depth, the thickness of its plank, and how far
/// north of the boards its middle is, in metres.
const BENCH: (f64, f64, f64, f64) = (0.42, 0.28, 0.05, 0.55);

/// Colour seen through an ankle hole: shadow.
const HOLE_DARK: [u8; 3] = [0x1c, 0x16, 0x10];

/// Builds the stocks, the boards along x, the bench to the north.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let oak = Paint::new(TIMBER, Surface::Wood);
  let post = Paint::new(POST_BROWN, Surface::Wood);
  let iron = Paint::new(IRON, Surface::Metal);
  let reach = SPAN / 2.0 + POST.0;

  kit.collide(Collider::rect(
    0.0,
    0.0,
    reach,
    POST.0 / 2.0,
    BOARD_AT + 2.0 * BOARD.0,
  ));
  kit.collide(Collider::rect(
    0.0,
    -BENCH.3,
    SPAN / 2.0,
    BENCH.1 / 2.0,
    BENCH.0,
  ));

  for side in [-1.0, 1.0] {
    kit.timber_at(
      [POST.0, POST.1, POST.0],
      Vec3::X * (side * (SPAN / 2.0 + POST.0 / 2.0)),
      &post,
    );
  }

  if kit.is_close() {
    for board in [0.0, 1.0] {
      kit.timber_at(
        [SPAN, BOARD.0 - 0.006, BOARD.1],
        Vec3::Y * (BOARD_AT + board * BOARD.0),
        &oak.toned(1.0 - 0.12 * board),
      );
    }
  } else {
    kit.boxed([SPAN, 2.0 * BOARD.0, BOARD.1], Vec3::Y * BOARD_AT, &oak);
  }

  kit.timber_at(
    [SPAN + POST.0, BENCH.2, BENCH.1],
    Vec3::new(0.0, BENCH.0 - BENCH.2, -BENCH.3),
    &oak,
  );

  for side in [-1.0, 1.0] {
    if kit.is_horizon() {
      break;
    }

    kit.timber_at(
      [BENCH.2 * 1.5, BENCH.0 - BENCH.2, BENCH.1 * 0.8],
      Vec3::new(side * (SPAN / 2.0 - 0.15), 0.0, -BENCH.3),
      &Paint::new(DARK_TIMBER, Surface::Wood),
    );
  }

  if !kit.is_near() {
    return kit.finish();
  }

  // The holes: each is cut half from each board, seen as a dark round on both faces.
  for hole in 0..HOLES.0 {
    let x = SPAN * ((real(hole) + 0.5) / real(HOLES.0) - 0.5);
    let middle = Vec3::new(x, BOARD_AT + BOARD.0, 0.0);

    kit.rod(
      (middle - Vec3::Z * (BOARD.1 / 2.0 + 0.002), HOLES.1),
      (middle + Vec3::Z * (BOARD.1 / 2.0 + 0.002), HOLES.1),
      ROUND_SIDES,
      &Paint::new(HOLE_DARK, Surface::Plain),
    );
  }

  // The hasp and staple that lock the upper board down.
  let lock = Vec3::new(SPAN / 2.0 - 0.02, BOARD_AT + BOARD.0, BOARD.1 / 2.0 + 0.008);

  kit.boxed([0.04, 0.2, 0.008], lock - Vec3::Y * 0.1, &iron);
  kit.rod(
    (lock + Vec3::new(-0.03, -0.08, 0.01), 0.006),
    (lock + Vec3::new(0.03, -0.08, 0.01), 0.006),
    THIN_SIDES,
    &iron,
  );
  kit.boxed(
    [0.05, 0.06, 0.02],
    lock + Vec3::new(0.0, -0.17, 0.012),
    &iron,
  );
  kit.finish()
}
