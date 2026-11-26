//! A surface turned about the vertical axis.

use std::f64::consts::TAU;

use super::solid::Solid;

/// One point of a profile: how far out from the axis, how high, and the outward normal
/// there as its part away from the axis and its part upward (together of length 1).
pub(super) type ProfilePoint = [f64; 4];

/// Adds to `solid` the surface swept by turning `profile` once about the y axis, in
/// `radial_segments` faces. The profile runs from its top to its bottom; the surface faces
/// away from the axis.
pub(super) fn lathe(solid: &mut Solid, profile: &[ProfilePoint], radial_segments: u32) {
  let mut rings: Vec<Vec<u32>> = Vec::new();

  for [radius, height, normal_out, normal_up] in profile {
    rings.push(
      (0..=radial_segments)
        .map(|segment| {
          let turn = f64::from(segment) / f64::from(radial_segments) * TAU;
          let (sin, cos) = turn.sin_cos();

          solid.corner(
            [radius * sin, *height, radius * cos],
            [normal_out * sin, *normal_up, normal_out * cos],
          )
        })
        .collect(),
    );
  }

  for pair in rings.windows(2) {
    let (upper, lower) = (&pair[0], &pair[1]);

    for (above, below) in upper.windows(2).zip(lower.windows(2)) {
      // Seen from outside, the turn runs to the right: upper left, lower left, upper right,
      // then upper right, lower left, lower right, both counter-clockwise.
      solid.triangles.push([above[0], below[0], above[1]]);
      solid.triangles.push([above[1], below[0], below[1]]);
    }
  }
}
