//! Full sacks stacked in a yard or on a quay: some stood on end, some laid in a pile.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::model::{Collider, Model};
use crate::number::real;

use crate::landmark::kit::Kit;
use crate::landmark::sack::{SACK_HALF_WIDTH, SACK_HEIGHT, lying, sack};

/// The sacks stood on end: metres east and south, and the size as a share of a full
/// sack.
const STANDING: [(f64, f64, f64); 3] = [(-0.7, -0.15, 1.0), (-0.25, -0.3, 0.95), (-0.5, 0.25, 1.0)];

/// The sacks laid in a pile: metres east, up and south, and the bearing of the neck.
const LAID: [(f64, f64, f64, f64); 5] = [
  (0.45, 0.0, -0.25, 1.57),
  (0.45, 0.0, 0.25, 1.62),
  (0.5, 0.31, 0.0, 1.5),
  (0.3, 0.0, 0.75, 0.2),
  (0.4, 0.6, 0.02, 1.7),
];

/// How much a laid sack flattens under its own weight and its neighbours', as a share
/// of its depth.
const SETTLED: f64 = 0.9;

/// Builds the stack.
pub(super) fn build(detail: Detail) -> Model {
  let mut kit = Kit::new(detail);

  for (number, (east, south, size)) in STANDING.into_iter().enumerate() {
    kit.collide(Collider::round(
      east,
      south,
      SACK_HALF_WIDTH * size,
      SACK_HEIGHT * size,
    ));
    sack(
      &mut kit,
      &Frame::at(Vec3::new(east, 0.0, south)),
      size,
      1.0 - 0.06 * real(number),
    );
  }

  for (number, (east, up, south, turn)) in LAID.into_iter().enumerate() {
    // On the horizon the pile is its two lowest sacks.
    if kit.is_horizon() && number >= 2 {
      break;
    }

    sack(
      &mut kit,
      &lying(Vec3::new(east, up * SETTLED, south), turn, 1.0),
      1.0,
      0.92 + 0.04 * real(number),
    );
  }

  kit.collide(Collider::rect(0.45, 0.3, SACK_HEIGHT / 2.0, 0.7, 0.6));
  kit.finish()
}
