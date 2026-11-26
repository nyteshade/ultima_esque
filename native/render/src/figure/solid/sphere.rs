//! A sphere, or the cap of one.

use super::lathe::{ProfilePoint, lathe};
use super::solid::Solid;

/// A sphere of `radius`, or its cap from the top pole down through `polar_reach` radians
/// (pi is the whole sphere), with `width_segments` faces round it and `height_segments`
/// rings of faces from the pole to where it ends. A cap is left open underneath, as
/// three.js leaves it.
pub(super) fn sphere(
  radius: f64,
  width_segments: u32,
  height_segments: u32,
  polar_reach: f64,
) -> Solid {
  let profile: Vec<ProfilePoint> = (0..=height_segments)
    .map(|ring| {
      let polar = f64::from(ring) / f64::from(height_segments) * polar_reach;
      let (sin, cos) = polar.sin_cos();

      [radius * sin, radius * cos, sin, cos]
    })
    .collect();
  let mut solid = Solid::default();

  lathe(&mut solid, &profile, width_segments);

  solid
}
