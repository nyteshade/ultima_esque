//! A double bed.

use crate::math::Vec3;
use crate::model::MarkerKind;

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::dark_wood;
use super::super::piece::Piece;
use super::super::piece_extent::BED_LENGTH;
use super::bed::BED_FOOT_HEIGHT;
use super::bedstead::{Bedstead, LYING_HEIGHT};

/// Width of a double bed, in metres: four and a half feet, the bed a couple shared.
const WIDTH: f64 = 1.4;

/// Height of a double bed's headboard, in metres: the best bed of the house has a
/// taller head than a servant's.
const HEAD_HEIGHT: f64 = 1.15;

/// How far from the middle of the bed each of the two sleepers lies, in metres.
const SLEEPER_OFFSET: f64 = 0.33;

/// The room a double bed takes.
pub(in crate::furniture) fn double_bed_extent() -> Extent {
  Extent::floor(WIDTH, BED_LENGTH, HEAD_HEIGHT)
}

/// A double bed with its tall headboard to the north, two pillows and a blanket of
/// `blanket`. It marks two places to lie.
pub(in crate::furniture) fn double_bed(kit: &mut Kit, piece: &Piece, blanket: [u8; 3]) {
  for side in [-1.0, 1.0] {
    kit.mark(
      MarkerKind::Bed,
      Vec3::new(side * SLEEPER_OFFSET, LYING_HEIGHT, 0.0),
    );
  }

  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  Bedstead {
    size: (WIDTH, BED_LENGTH),
    ends: (HEAD_HEIGHT, BED_FOOT_HEIGHT),
    lift: 0.0,
    posts: true,
    pillows: 2,
    blanket,
  }
  .build(kit);
}
