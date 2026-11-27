//! A bunk: two beds one over the other on shared posts.

use crate::math::Vec3;
use crate::model::MarkerKind;

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::dark_wood;
use super::super::piece::Piece;
use super::super::piece_extent::{BED_LENGTH, BED_WIDTH};
use super::bedstead::{BED_POST, Bedstead, LYING_HEIGHT};

/// How far the upper bed is above the lower, in metres: room to sit up in the lower
/// one, 0.95 m from tick to tick.
const UPPER_LIFT: f64 = 0.95;

/// Height of the four posts, in metres: they rise past the upper bed as its guard.
const HEIGHT: f64 = 1.8;

/// Height of the boards at each end of each bed above its rail, in metres: low, so
/// the lower sleeper is not boxed in.
const END_BOARD: f64 = 0.5;

/// Radius of the rungs up the foot end, in metres.
const RUNG: f64 = 0.016;

/// Sides of a rung up close.
const RUNG_SIDES: usize = 8;

/// Heights of the rungs up the foot end, in metres: a foot apart from the lower bed's
/// board to the upper bed's rail.
const RUNGS: [f64; 2] = [0.72, 0.98];

/// The room a bunk takes.
pub(in crate::furniture) fn bunk_bed_extent() -> Extent {
  Extent::floor(BED_WIDTH, BED_LENGTH, HEIGHT)
}

/// A bunk with its head to the north: four tall posts carrying two beds, each made up
/// with a blanket of `blanket`, and rungs up the foot end. It marks both places to lie.
pub(in crate::furniture) fn bunk_bed(kit: &mut Kit, piece: &Piece, blanket: [u8; 3]) {
  for lift in [0.0, UPPER_LIFT] {
    kit.mark(MarkerKind::Bed, Vec3::Y * (LYING_HEIGHT + lift));
  }

  if kit.is_stand_in() {
    kit.stand_in(piece, &dark_wood());

    return;
  }

  let (post_x, post_z) = ((BED_WIDTH - BED_POST) / 2.0, (BED_LENGTH - BED_POST) / 2.0);

  for side in [-1.0, 1.0] {
    for end in [-1.0, 1.0] {
      kit.worn(
        &dark_wood(),
        [BED_POST, HEIGHT, BED_POST],
        Vec3::new(side * post_x, 0.0, end * post_z),
      );
    }
  }

  for lift in [0.0, UPPER_LIFT] {
    Bedstead {
      size: (BED_WIDTH, BED_LENGTH),
      ends: (END_BOARD, END_BOARD),
      lift,
      posts: false,
      pillows: 1,
      blanket,
    }
    .build(kit);
  }

  for y in RUNGS {
    kit.bar(
      &dark_wood(),
      Vec3::new(-post_x, y, post_z),
      Vec3::new(post_x, y, post_z),
      RUNG,
      RUNG_SIDES,
    );
  }
}
