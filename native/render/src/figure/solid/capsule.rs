//! A cylinder with a half sphere at each end.

use std::f64::consts::FRAC_PI_2;

use super::lathe::{ProfilePoint, lathe};
use super::solid::Solid;

/// A capsule standing on end: a cylinder `middle` long and `radius` thick with a half
/// sphere at each end, so `middle + 2 * radius` from tip to tip. Each cap has `cap_segments`
/// rings of faces and the whole has `radial_segments` faces round it.
pub(super) fn capsule(radius: f64, middle: f64, cap_segments: u32, radial_segments: u32) -> Solid {
  let half = middle * 0.5;
  let cap = |centre: f64, from: f64| {
    (0..=cap_segments).map(move |ring| -> ProfilePoint {
      // The angle down from the top pole: a quarter turn per cap.
      let polar = from + f64::from(ring) / f64::from(cap_segments) * FRAC_PI_2;
      let (sin, cos) = polar.sin_cos();

      [radius * sin, centre + radius * cos, sin, cos]
    })
  };
  // The upper cap ends and the lower begins at the capsule's widest, so the face between
  // those two rings is the cylinder.
  let profile: Vec<ProfilePoint> = cap(half, 0.0).chain(cap(-half, FRAC_PI_2)).collect();
  let mut solid = Solid::default();

  lathe(&mut solid, &profile, radial_segments);

  solid
}
