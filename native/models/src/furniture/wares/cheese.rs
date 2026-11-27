//! A wheel of hard cheese.

use crate::math::Vec3;
use crate::mesh::Paint;

use super::super::kit::Kit;
use super::super::palette::plain;

/// Colour of a waxed, cloth-bound rind: a deep straw yellow.
const RIND: [u8; 3] = [0xd2, 0xa8, 0x48];

/// Radius of a wheel of cheese, in metres: a ten-pound farmhouse truckle, ten inches
/// across.
pub(in crate::furniture) const CHEESE_RADIUS: f64 = 0.125;

/// Height of a wheel of cheese, in metres: four inches.
pub(in crate::furniture) const CHEESE_HEIGHT: f64 = 0.1;

/// The wheel's outline, each (share of the radius, share of the height): a flat foot,
/// a shoulder rounded where the cloth was drawn tight, a straight side, the same
/// shoulder above and the flat top.
const OUTLINE: [(f64, f64); 6] = [
  (0.86, 0.0),
  (0.97, 0.08),
  (1.0, 0.22),
  (1.0, 0.78),
  (0.97, 0.92),
  (0.86, 1.0),
];

/// Sides of a wheel up close.
const SIDES: usize = 20;

/// The paint of a cheese's rind.
pub(in crate::furniture) fn rind() -> Paint {
  plain(RIND)
}

/// A wheel of cheese standing at `at`.
pub(in crate::furniture) fn cheese(kit: &mut Kit, at: Vec3) {
  if kit.shows(CHEESE_RADIUS) {
    kit.turned_to(&rind(), &OUTLINE, (CHEESE_RADIUS, CHEESE_HEIGHT), SIDES, at);
  }
}
