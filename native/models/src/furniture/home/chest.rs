//! An iron-bound chest.

use super::super::kit::Kit;
use super::super::palette::wood;
use super::super::piece::Piece;
use super::super::piece_extent::{CHEST_DEPTH, CHEST_HEIGHT, CHEST_WIDTH};
use super::coffer::Coffer;

/// How high the chest's domed lid rises over its body, in metres: a third of its
/// height, so rain and a sitter both slide off.
const LID_RISE: f64 = 0.17;

/// A chest with a domed lid on four stile feet, bound with three iron straps, with a
/// lock and hasp in front and a drop handle at each end.
pub(in crate::furniture) fn chest(kit: &mut Kit, piece: &Piece) {
  if kit.is_stand_in() {
    kit.stand_in(piece, &wood());

    return;
  }

  Coffer {
    size: [CHEST_WIDTH, CHEST_HEIGHT, CHEST_DEPTH],
    lid_rise: LID_RISE,
    straps: 3,
    locks: 1,
  }
  .build(kit);
}
