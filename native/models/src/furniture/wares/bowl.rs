//! A turned wooden bowl.

use crate::math::Vec3;
use crate::mesh::Paint;

use super::super::kit::Kit;

/// Radius of a bowl at its rim, in metres: an eating bowl is seven inches across.
const RIM: f64 = 0.09;

/// Height of a bowl, in metres.
pub(in crate::furniture) const BOWL_HEIGHT: f64 = 0.06;

/// The bowl's outline, each (share of the rim's radius, share of the height): a foot
/// ring, the swelling side, the rim, and the hollow back down to the floor.
const OUTLINE: [(f64, f64); 7] = [
  (0.4, 0.0),
  (0.75, 0.3),
  (1.0, 1.0),
  (0.92, 1.0),
  (0.68, 0.42),
  (0.3, 0.2),
  (0.0, 0.18),
];

/// Sides of a bowl up close.
const SIDES: usize = 16;

/// A bowl of `paint` standing at `at`.
pub(in crate::furniture) fn bowl(kit: &mut Kit, paint: &Paint, at: Vec3) {
  if kit.shows(RIM) {
    kit.turned_to(paint, &OUTLINE, (RIM, BOWL_HEIGHT), SIDES, at);
  }
}
