//! A plate: pewter, or a wooden trencher.

use std::f64::consts::FRAC_PI_2;

use crate::math::{Frame, Vec3};
use crate::mesh::Paint;

use super::super::kit::Kit;

/// Radius of a plate, in metres: nine inches across.
pub(in crate::furniture) const PLATE_RADIUS: f64 = 0.115;

/// Height of a plate lying flat, in metres.
const HEIGHT: f64 = 0.02;

/// The plate's outline, each (share of the radius, share of the height): the foot, the
/// rising rim, its edge, and the well.
const OUTLINE: [(f64, f64); 6] = [
  (0.55, 0.0),
  (1.0, 0.8),
  (1.0, 1.0),
  (0.6, 0.45),
  (0.5, 0.4),
  (0.0, 0.4),
];

/// Sides of a plate up close.
const SIDES: usize = 20;

/// A plate of `paint` lying at `at`.
pub(in crate::furniture) fn plate(kit: &mut Kit, paint: &Paint, at: Vec3) {
  if kit.shows(PLATE_RADIUS) {
    kit.turned_to(paint, &OUTLINE, (PLATE_RADIUS, HEIGHT), SIDES, at);
  }
}

/// A plate of `paint` stood on its rim at `at` and leant back against whatever is
/// behind it (to the north) by `lean` radians, its face to the south: how a dresser
/// shows its plates.
pub(in crate::furniture) fn plate_on_edge(kit: &mut Kit, paint: &Paint, at: Vec3, lean: f64) {
  let stand = Frame::IDENTITY
    .moved(Vec3::Z * -PLATE_RADIUS)
    .turned_about(Vec3::X, FRAC_PI_2 - lean)
    .moved(at);

  kit.within(&stand, |kit| plate(kit, paint, Vec3::ZERO));
}
