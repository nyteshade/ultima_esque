//! A pillow.

use crate::math::Vec3;
use crate::mesh::Paint;

use super::super::form::rounded;
use super::super::kit::Kit;

/// Sides of a pillow's section up close.
const SIDES: usize = 14;

/// How many steps round each end of a pillow off.
const ENDS: usize = 3;

/// How much thinner a pillow is at its two ends than in its middle, as a share: the
/// stuffing gathers in the middle of a sewn bag.
const END_SHARE: f64 = 0.7;

/// A pillow of `paint`, `size` (width along x, height, depth along z) metres, with the
/// middle of its underside at `at`: a stuffed linen bag, plumper in the middle.
pub(in crate::furniture) fn pillow(kit: &mut Kit, paint: &Paint, size: [f64; 3], at: Vec3) {
  let [width, height, depth] = size;

  // By its width: a pillow is a patch of white on the bed long after its height is lost.
  if !kit.shows(width / 2.0) {
    return;
  }

  let middle = at + Vec3::Y * (height / 2.0);
  let end = height / 2.0 * END_SHARE;
  // The rounded ends stand out by the lesser half-measure of the end stations.
  let reach = width / 2.0 - end;
  let stations = [
    (middle - Vec3::X * reach, depth / 2.0 * END_SHARE, end),
    (middle, depth / 2.0, height / 2.0),
    (middle + Vec3::X * reach, depth / 2.0 * END_SHARE, end),
  ];

  kit.body(paint, &rounded(&stations, Vec3::Z, Vec3::Y, ENDS), SIDES);
}
