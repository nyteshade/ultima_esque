//! An aumbry: a tall cupboard with two boarded doors on iron strap hinges.

use crate::math::Vec3;

use super::super::across::Across;
use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, iron, wood};
use super::super::piece::Piece;

/// Width of the cupboard, in metres: surviving aumbries are three to four feet wide.
const WIDTH: f64 = 1.05;

/// Depth of the cupboard, in metres: a foot and a half, the depth of a folded cloak.
const DEPTH: f64 = 0.46;

/// Height of the cupboard, in metres: its top shelf within a hand's reach at 1.75 m.
const HEIGHT: f64 = 1.78;

/// How far the cornice and the plinth stand out beyond the carcass all round, in metres.
const MOULDING: f64 = 0.02;

/// Height of the cornice, in metres.
const CORNICE: f64 = 0.05;

/// Height of the plinth, in metres: the carcass is kept off a damp floor.
const PLINTH: f64 = 0.1;

/// Thickness of the carcass's boards, in metres: one-inch oak.
const BOARD: f64 = 0.026;

/// Width of the stile between and beside the doors, in metres.
const STILE: f64 = 0.07;

/// Thickness of a door, in metres.
const DOOR: f64 = 0.022;

/// Width of one board of a door, in metres.
const DOOR_BOARD: f64 = 0.15;

/// A strap hinge: its height and thickness, in metres, and its length as a share of the
/// door's width.
const HINGE: (f64, f64, f64) = (0.035, 0.006, 0.7);

/// Where the two hinges of a door sit, as shares of its height.
const HINGES: [f64; 2] = [0.15, 0.85];

/// The latch plate on the meeting stile: its width, height and thickness, in metres.
const LATCH: [f64; 3] = [0.03, 0.09, 0.008];

/// The room a cupboard takes.
pub(in crate::furniture) fn cupboard_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, HEIGHT)
}

/// A cupboard with its back to the north: a boarded carcass on a plinth under a
/// cornice, and two doors of upright boards hung on iron straps, with a latch between.
pub(in crate::furniture) fn cupboard(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  let (body_width, body_depth) = (WIDTH - MOULDING * 2.0, DEPTH - MOULDING * 2.0);
  let body_height = HEIGHT - CORNICE - PLINTH;
  let front = body_depth / 2.0;

  kit.worn(&dark_wood(), [WIDTH, PLINTH, DEPTH], Vec3::ZERO);
  kit.worn(
    &dark_wood(),
    [WIDTH, CORNICE, DEPTH],
    Vec3::Y * (HEIGHT - CORNICE),
  );

  for side in [-1.0, 1.0] {
    kit.worn(
      &dark_wood(),
      [BOARD, body_height, body_depth],
      Vec3::new(side * (body_width - BOARD) / 2.0, PLINTH, 0.0),
    );
  }

  // The back and the dark inside, as one box behind the doors.
  kit.block(
    &dark_wood().toned(INSIDE_TONE),
    [
      body_width - BOARD * 2.0,
      body_height,
      body_depth - DOOR - BOARD,
    ],
    Vec3::new(0.0, PLINTH, -(DOOR + BOARD) / 2.0 + BOARD / 2.0),
  );

  let opening = body_width - BOARD * 2.0;
  let door_width = (opening - STILE) / 2.0;
  let door_z = front - DOOR / 2.0;

  kit.worn(
    &dark_wood(),
    [STILE, body_height, DOOR + BOARD],
    Vec3::new(0.0, PLINTH, front - (DOOR + BOARD) / 2.0),
  );

  for side in [-1.0, 1.0] {
    let x = side * (STILE + door_width) / 2.0;

    kit.planks(
      &wood(),
      [
        door_width - DOOR_GAP * 2.0,
        body_height - DOOR_GAP * 2.0,
        DOOR,
      ],
      Vec3::new(x, PLINTH + DOOR_GAP, door_z),
      Across::X,
      DOOR_BOARD,
    );

    if kit.shows(HINGE.0) {
      for share in HINGES {
        let length = door_width * HINGE.2;

        kit.block(
          &iron(),
          [length, HINGE.0, HINGE.1],
          Vec3::new(
            side * (opening / 2.0 - length / 2.0),
            PLINTH + body_height * share - HINGE.0 / 2.0,
            front + HINGE.1 / 2.0,
          ),
        );
      }
    }
  }

  if kit.shows(LATCH[0]) {
    kit.block(
      &iron(),
      LATCH,
      Vec3::new(0.0, PLINTH + body_height / 2.0, front + LATCH[2] / 2.0),
    );
  }
}

/// How dark the inside of the cupboard is beside its outside: the shadow seen through
/// the joints of the doors.
const INSIDE_TONE: f64 = 0.5;

/// The gap round a door, in metres: a door is hung with a sixteenth of an inch to
/// spare, opened to three millimetres by wear.
const DOOR_GAP: f64 = 0.003;
