//! A table knife.

use crate::math::Vec3;

use super::super::kit::Kit;
use super::super::palette::{dark_wood, steel};

/// A knife's blade: its length, its thickness and its width, in metres. A six-inch
/// blade an inch wide, drawn 3 mm thick so its back takes the light.
const BLADE: [f64; 3] = [0.15, 0.003, 0.024];

/// The haft's length and its radius, in metres: four inches of turned boxwood.
const HAFT: (f64, f64) = (0.1, 0.009);

/// Sides of the haft up close.
const HAFT_SIDES: usize = 8;

/// A knife lying along x with the butt of its haft at `at` and its point to the east.
pub(in crate::furniture) fn knife(kit: &mut Kit, at: Vec3) {
  if !kit.shows(BLADE[2]) {
    return;
  }

  let axis = at + Vec3::Y * HAFT.1;

  kit.bar(
    &dark_wood(),
    axis,
    axis + Vec3::X * HAFT.0,
    HAFT.1,
    HAFT_SIDES,
  );
  kit.block(
    &steel(),
    BLADE,
    at + Vec3::new(HAFT.0 + BLADE[0] / 2.0, HAFT.1 - BLADE[1] / 2.0, 0.0),
  );
}
