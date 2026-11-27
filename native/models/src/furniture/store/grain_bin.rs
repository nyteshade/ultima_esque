//! A grain ark: a boarded bin with a sloping lid.

use crate::math::{Frame, Vec3};

use super::super::across::Across;
use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, wood};
use super::super::piece::Piece;

/// Length of the ark, in metres: four and a half feet, holding twelve bushels.
const WIDTH: f64 = 1.4;

/// Depth of the ark, in metres.
const DEPTH: f64 = 0.7;

/// Height of the ark's back, in metres.
const BACK: f64 = 1.0;

/// Height of the ark's front, in metres: 0.82, low enough to reach the floor of it
/// with a scoop.
const FRONT: f64 = 0.82;

/// Side of the four corner posts, in metres.
const POST: f64 = 0.08;

/// Thickness of the boards, in metres.
const BOARD: f64 = 0.028;

/// Width of one board, in metres.
const BOARD_WIDTH: f64 = 0.22;

/// How far the posts lift the ark's floor off the ground, in metres: out of reach of
/// damp and mice.
const FEET: f64 = 0.1;

/// How far the lid overhangs the front and the ends, in metres.
const OVERHANG: f64 = 0.03;

/// A strap hinge on the lid: its width, thickness and length, in metres.
const HINGE: [f64; 3] = [0.04, 0.006, 0.4];

/// Where the two hinges sit, as shares of the ark's length from its middle.
const HINGES: [f64; 2] = [-0.3, 0.3];

/// The room a grain ark takes.
pub(in crate::furniture) fn grain_bin_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, BACK + BOARD + HINGE[1])
}

/// A grain ark with its back to the north: four posts, boarded sides, and a lid that
/// slopes down to the front on two iron strap hinges.
pub(in crate::furniture) fn grain_bin(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &wood());

    return;
  }

  let (body_width, body_depth) = (WIDTH - OVERHANG * 2.0, DEPTH - OVERHANG);
  let back = -DEPTH / 2.0;
  let middle_z = back + body_depth / 2.0;
  let (post_x, post_z) = ((body_width - POST) / 2.0, (body_depth - POST) / 2.0);

  for side in [-1.0, 1.0] {
    kit.worn(
      &dark_wood(),
      [POST, BACK, POST],
      Vec3::new(side * post_x, 0.0, middle_z - post_z),
    );
    kit.worn(
      &dark_wood(),
      [POST, FRONT, POST],
      Vec3::new(side * post_x, 0.0, middle_z + post_z),
    );
    // An end: boarded to the front's height; the wedge above it is under the lid.
    kit.planks(
      &wood(),
      [BOARD, FRONT - FEET, body_depth - POST * 2.0],
      Vec3::new(side * (body_width - BOARD) / 2.0, FEET, middle_z),
      Across::Z,
      BOARD_WIDTH,
    );
  }

  kit.planks(
    &wood(),
    [body_width - POST * 2.0, BACK - FEET, BOARD],
    Vec3::new(0.0, FEET, middle_z - post_z),
    Across::X,
    BOARD_WIDTH,
  );
  kit.planks(
    &wood(),
    [body_width - POST * 2.0, FRONT - FEET, BOARD],
    Vec3::new(0.0, FEET, middle_z + post_z),
    Across::X,
    BOARD_WIDTH,
  );
  // The floor and the dark inside.
  kit.block(
    &dark_wood(),
    [body_width - BOARD, FRONT - FEET - BOARD, body_depth - BOARD],
    Vec3::new(0.0, FEET, middle_z),
  );

  // The lid: hinged along the back, sloping down to overhang the front.
  let run = DEPTH - BOARD;
  let slope = ((BACK - FRONT) / run).atan();
  let length = run / slope.cos();
  let lid = Frame::IDENTITY
    .moved(Vec3::Z * (length / 2.0))
    .turned_about(Vec3::X, slope)
    .moved(Vec3::new(0.0, BACK, back + BOARD / 2.0));

  kit.within(&lid, |kit| {
    kit.planks(
      &wood(),
      [WIDTH, BOARD, length],
      Vec3::ZERO,
      Across::X,
      BOARD_WIDTH,
    );

    if kit.shows(HINGE[0]) {
      for share in HINGES {
        kit.block(
          &iron(),
          HINGE,
          Vec3::new(WIDTH * share, BOARD, -length / 2.0 + HINGE[2] / 2.0),
        );
      }
    }
  });
}
