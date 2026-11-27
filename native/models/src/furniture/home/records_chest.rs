//! A records chest: a strongbox for rolls and seals.

use crate::math::Vec3;

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::palette::{dark_wood, linen};
use super::coffer::Coffer;

/// Width of the chest, in metres: two and a half feet, a court roll laid lengthways.
const WIDTH: f64 = 0.78;

/// Depth of the chest, in metres.
const DEPTH: f64 = 0.42;

/// Height of the chest to its flat lid, in metres: low enough to sit on.
const HEIGHT: f64 = 0.46;

/// Thickness of its flat lid, in metres.
const LID: f64 = 0.03;

/// How many straps bind it: a muniment chest is more iron than wood.
const STRAPS: usize = 5;

/// A roll of parchment left on the lid: its radius and length, in metres.
const ROLL: (f64, f64) = (0.03, 0.3);

/// Sides of a roll up close.
const ROLL_SIDES: usize = 10;

/// The room a records chest takes, with the rolls lying on it.
pub(in crate::furniture) fn records_chest_extent() -> Extent {
  Extent::floor(WIDTH, DEPTH, HEIGHT + ROLL.0 * 2.0)
}

/// A flat-lidded strongbox bound with five iron straps and shut with two locks, with
/// two rolls of parchment lying on its lid.
pub(in crate::furniture) fn records_chest(kit: &mut Kit) {
  if kit.is_stand_in() {
    kit.block(&dark_wood(), [WIDTH, HEIGHT, DEPTH], Vec3::ZERO);

    return;
  }

  Coffer {
    size: [WIDTH, HEIGHT, DEPTH],
    lid_rise: LID,
    straps: STRAPS,
    locks: 2,
  }
  .build(kit);

  // The rolls are kept short of the horizon, however thin: left out where a roll
  // falls under the smallest thing shown, the pale tenth of the lid they cover went
  // with them and the chest darkened by a third.
  for (x, z) in ROLLS_AT {
    let middle = Vec3::new(WIDTH * x, HEIGHT + ROLL.0, DEPTH * z / 2.0);

    kit.bar(
      &linen(),
      middle - Vec3::X * (ROLL.1 / 2.0),
      middle + Vec3::X * (ROLL.1 / 2.0),
      ROLL.0,
      ROLL_SIDES,
    );
  }
}

/// Where the two rolls lie on the lid, each as shares of the chest's width from its
/// middle and of half its depth.
const ROLLS_AT: [(f64, f64); 2] = [(-0.12, -0.3), (0.08, 0.25)];
