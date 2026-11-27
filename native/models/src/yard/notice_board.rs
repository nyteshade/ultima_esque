//! A notice board on two posts under a little roof, with notices nailed to it.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};
use crate::shape::quad_sheet;

use crate::landmark::kit::{Boards, Chance, Kit, Pitch};
use crate::landmark::palette::{BOARD_BROWN, LINEN, POST_BROWN, SHINGLE};

/// Width and height of the board, in metres: 4 ft by 3 ft.
const BOARD: (f64, f64) = (1.2, 0.9);

/// Height of the board's foot, in metres: its middle is at eye height.
const BOARD_AT: f64 = 1.05;

/// Side and height of the posts, in metres.
const POST: (f64, f64) = (0.1, 2.15);

/// The little roof: half its span, its rise, and how far it overhangs each end, in
/// metres.
const ROOF: (f64, f64, f64) = (0.24, 0.16, 0.12);

/// One shingle of the roof: width, length and thickness, in metres.
const SHINGLES: (f64, f64, f64) = (0.11, 0.2, 0.012);

/// The notices: metres east of the middle, metres above the board's foot, width and
/// height.
const NOTICES: [(f64, f64, f64, f64); 4] = [
  (-0.38, 0.42, 0.28, 0.38),
  (-0.02, 0.5, 0.21, 0.3),
  (0.3, 0.38, 0.3, 0.42),
  (0.05, 0.1, 0.36, 0.24),
];

/// How far a notice hangs out of square, at most, in radians.
const ASKEW: f64 = 0.07;

/// Seed of the boards and notices. Any fixed number serves.
const SEED: u32 = 7_702;

/// Builds the notice board, facing south.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let post = Paint::new(POST_BROWN, Surface::Wood);
  let aside = BOARD.0 / 2.0 + POST.0 / 2.0;

  kit.collide(Collider::rect(
    0.0,
    0.0,
    aside + POST.0 / 2.0,
    POST.0 / 2.0,
    POST.1,
  ));

  for side in [-1.0, 1.0] {
    kit.timber_at([POST.0, POST.1, POST.0], Vec3::X * (side * aside), &post);
  }

  // The board's planks run across, stood on edge.
  kit.boards(
    &Boards {
      width: BOARD.1,
      length: BOARD.0,
      thickness: 0.025,
      board: 0.16,
      gap: 0.004,
    },
    &Frame {
      x: Vec3::Y,
      y: Vec3::Z,
      z: Vec3::X,
      origin: Vec3::new(0.0, BOARD_AT + BOARD.1 / 2.0, 0.0),
    },
    &Paint::new(BOARD_BROWN, Surface::Wood),
    SEED,
  );

  let pitch = Pitch {
    along: BOARD.0 + 2.0 * POST.0 + 2.0 * ROOF.2,
    slope: ROOF.0.hypot(ROOF.1),
    steep: ROOF.1.atan2(ROOF.0),
    shingle: SHINGLES,
  };

  for side in [-1.0, 1.0] {
    kit.shingled(
      &pitch,
      &pitch.falling(Vec3::Y * (POST.1 + ROOF.1), side),
      &Paint::new(SHINGLE, Surface::Wood),
      SEED + 1,
    );
  }

  // The notices are kept at every level but the horizon: four sheets, a fifth of the
  // board's face, whose pale paper is what the board is known by from across a square.
  if !kit.is_horizon() {
    let mut chance = Chance::new(SEED, 4);
    let paper = Paint::new(LINEN, Surface::Cloth);

    for (east, up, wide, tall) in NOTICES {
      let turn = chance.about(ASKEW);
      let across = Vec3::new(turn.cos(), turn.sin(), 0.0) * wide;
      let along = Vec3::new(-turn.sin(), turn.cos(), 0.0) * tall;

      kit.sheet(
        &quad_sheet(
          Vec3::new(
            east - wide / 2.0,
            BOARD_AT + up,
            0.03 + 0.002 * chance.unit(),
          ),
          across,
          along,
        ),
        &paper.toned(chance.tone(0.12)),
      );
    }
  }

  kit.finish()
}
