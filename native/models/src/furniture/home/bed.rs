//! A single bed.

use crate::math::Vec3;
use crate::model::MarkerKind;

use super::super::kit::Kit;
use super::super::palette::dark_wood;
use super::super::piece::Piece;
use super::super::piece_extent::{BED_HEAD_HEIGHT, BED_LENGTH, BED_WIDTH};
use super::bedstead::{Bedstead, LYING_HEIGHT};

/// Height of the posts at the foot of the bed, in metres: low, so the sleeper sees the
/// room over them.
pub(in crate::furniture) const BED_FOOT_HEIGHT: f64 = 0.58;

/// A single bed with its headboard to the north, covered with a blanket of `blanket`.
pub(in crate::furniture) fn bed(kit: &mut Kit, piece: &Piece, blanket: [u8; 3]) {
  kit.mark(MarkerKind::Bed, Vec3::Y * LYING_HEIGHT);

  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  Bedstead {
    size: (BED_WIDTH, BED_LENGTH),
    ends: (BED_HEAD_HEIGHT, BED_FOOT_HEIGHT),
    lift: 0.0,
    posts: true,
    pillows: 1,
    blanket,
  }
  .build(kit);
}
