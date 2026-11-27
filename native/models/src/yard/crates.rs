//! Wooden crates and chests stacked in a yard or on a quay.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Surface};
use crate::model::{Collider, Model};

use crate::landmark::kit::{Kit, mixed};
use crate::landmark::palette::{BOARD_BROWN, DARK_TIMBER, TIMBER};

/// The crates: metres east, up and south of the middle of the stack, the turn in
/// radians, and the size (width, height, depth) in metres. A packing case a man and
/// a mate can lift is 2 to 3 ft each way.
const CRATES: [(f64, f64, f64, f64, [f64; 3]); 6] = [
  (-0.55, 0.0, 0.0, 0.05, [0.9, 0.6, 0.7]),
  (0.45, 0.0, -0.1, -0.08, [0.8, 0.7, 0.8]),
  (-0.45, 0.6, 0.02, 0.25, [0.7, 0.5, 0.6]),
  (0.5, 0.7, -0.08, -0.3, [0.55, 0.45, 0.55]),
  (0.1, 0.0, 0.85, 0.5, [0.6, 0.45, 0.5]),
  (-0.5, 1.1, 0.0, -0.1, [0.45, 0.3, 0.4]),
];

/// Width and thickness of the battens nailed round a crate's faces, in metres.
const BATTEN: (f64, f64) = (0.07, 0.018);

/// Builds the stack.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);
  let paints = [TIMBER, BOARD_BROWN].map(|color| Paint::new(color, Surface::Wood));
  let dark = Paint::new(DARK_TIMBER, Surface::Wood);

  for (number, (east, up, south, turn, size)) in CRATES.into_iter().enumerate() {
    let base = Vec3::new(east, up, south);
    let [wide, tall, deep] = size;

    if up == 0.0 {
      kit.collide(
        Collider::rect(east, south, wide / 2.0, deep / 2.0, tall).placed(turn, Vec3::ZERO),
      );
    }

    // On the horizon the two smallest are left out.
    if kit.is_horizon() && number >= 4 {
      continue;
    }

    // Where the battens are not built, the boards are painted the mean of boards and
    // battens: two battens across the length of the lid and of each long face.
    let boards = if kit.is_near() {
      paints[number % 2]
    } else {
      mixed(&paints[number % 2], &dark, 2.0 * BATTEN.0 / wide)
    };

    kit.timber(size, &Frame::IDENTITY.turned_y(turn).moved(base), &boards);

    if !kit.is_near() {
      continue;
    }

    // Battens: one round each end of the two long faces, and two across the lid.
    let frame = Frame::IDENTITY.turned_y(turn).moved(base);

    for end in [-1.0, 1.0] {
      let x = end * (wide / 2.0 - BATTEN.0);

      for face in [-1.0, 1.0] {
        kit.timber(
          [BATTEN.0, tall, BATTEN.1],
          &Frame::at(Vec3::new(x, 0.0, face * (deep / 2.0 + BATTEN.1 / 2.0))).then(&frame),
          &dark,
        );
      }

      kit.timber(
        [BATTEN.0, BATTEN.1, deep],
        &Frame::at(Vec3::new(x, tall, 0.0)).then(&frame),
        &dark,
      );
    }
  }

  kit.finish()
}
