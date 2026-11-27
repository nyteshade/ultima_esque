//! A dais: the low boarded platform the high table or a throne stands on.

use crate::math::Vec3;

use super::super::across::Across;
use super::super::extent::{Extent, Standing};
use super::super::kit::Kit;
use super::super::palette::{dark_wood, wood};

/// Height of each of the dais's two steps, in metres: 0.11, half a stair's rise, so
/// the whole dais is one easy step of 0.22 m taken in two.
const STEP: f64 = 0.11;

/// Height of the dais's top above the floor, in metres: surviving hall daises stand
/// six inches to a foot above the body of the hall.
pub(in crate::furniture) const DAIS_HEIGHT: f64 = STEP * 2.0;

/// Width of the lower step's tread along the front and the two ends, in metres: a
/// foot's length.
pub(in crate::furniture) const DAIS_TREAD: f64 = 0.3;

/// Thickness of the boards the dais is decked and faced with, in metres.
const BOARD: f64 = 0.035;

/// Width of one board of its deck, in metres: nine-inch boards.
const BOARD_WIDTH: f64 = 0.23;

/// How far each deck oversails the face under it, in metres: a nosing.
const NOSING: f64 = 0.02;

/// The room a dais `width` by `depth` metres takes. It lies on the floor and is
/// walked over; its height is the height of its top.
pub(in crate::furniture) fn dais_extent(width: f64, depth: f64) -> Extent {
  Extent::floor(width, depth, DAIS_HEIGHT).standing(Standing::Flat)
}

/// A dais `width` by `depth` metres, its back to the north: a lower step all round
/// the front and the two ends, and the upper deck set back from it by a tread, each
/// decked with boards over a boarded face.
pub(in crate::furniture) fn dais(kit: &mut Kit, width: f64, depth: f64) {
  // The lower step fills the whole footprint; the upper deck stands back from the
  // front and the ends, flush with the back.
  let tiers = [
    (width, depth, 0.0, 0.0),
    (
      (width - DAIS_TREAD * 2.0).max(DAIS_TREAD),
      (depth - DAIS_TREAD).max(DAIS_TREAD),
      STEP,
      -DAIS_TREAD.min(depth / 2.0) / 2.0,
    ),
  ];

  for (tier_width, tier_depth, foot, z) in tiers {
    kit.block(
      &dark_wood(),
      [tier_width - NOSING * 2.0, STEP - BOARD, tier_depth - NOSING],
      Vec3::new(0.0, foot, z - NOSING / 2.0),
    );
    kit.planks(
      &wood(),
      [tier_width, BOARD, tier_depth],
      Vec3::new(0.0, foot + STEP - BOARD, z),
      Across::Z,
      BOARD_WIDTH,
    );
  }
}
