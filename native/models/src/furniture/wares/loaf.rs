//! A loaf of bread.

use crate::math::Vec3;
use crate::mesh::Paint;

use super::super::form::rounded;
use super::super::kit::Kit;
use super::super::palette::plain;

/// Colour of a well-baked wheaten crust. Same value as the loaf in
/// `renderer/interiors/furniture/tableware.js`.
const CRUST: [u8; 3] = [0xc9, 0xa5, 0x6a];

/// Half the length, half the width and the height of a loaf, in metres: a two-pound
/// household loaf, eleven inches long, six wide and four high.
pub(in crate::furniture) const LOAF: (f64, f64, f64) = (0.14, 0.075, 0.1);

/// How much smaller a loaf's section is at its two ends than in its middle.
const END_SHARE: f64 = 0.78;

/// How far under what it lies on the middle of a loaf's round section is, as a share of
/// its height: dough settles flat on the oven floor, so a loaf is widest low down.
const SETTLED: f64 = 0.12;

/// Sides of a loaf's section up close.
const SIDES: usize = 14;

/// How many steps round each end of a loaf off.
const ENDS: usize = 3;

/// The paint of a loaf's crust.
pub(in crate::furniture) fn crust() -> Paint {
  plain(CRUST)
}

/// A loaf lying along x with the middle of its underside at `at`: a long cob, fuller in
/// the middle, flat where it lay on the oven floor.
pub(in crate::furniture) fn loaf(kit: &mut Kit, at: Vec3) {
  let (half_length, half_width, height) = LOAF;

  if !kit.shows(half_length) {
    return;
  }

  let half_height = height * (0.5 + SETTLED / 2.0);
  let middle = at + Vec3::Y * (height - half_height);
  let end = (half_width * END_SHARE, half_height * END_SHARE);
  // The rounded ends stand out by the lesser half-measure of the end stations.
  let reach = Vec3::X * (half_length - end.0.min(end.1));
  let stations = [
    (middle - reach, end.0, end.1),
    (middle, half_width, half_height),
    (middle + reach, end.0, end.1),
  ];

  kit.body(&crust(), &rounded(&stations, Vec3::Z, Vec3::Y, ENDS), SIDES);
}
