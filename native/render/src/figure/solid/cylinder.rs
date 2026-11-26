//! A cylinder or a cut-off cone, with flat ends.

use std::f64::consts::TAU;

use super::lathe::lathe;
use super::solid::Solid;

/// Adds a flat end to `solid`: a disc of `radius` at `height`, facing up or down, as a fan
/// of `radial_segments` triangles. An end of no radius is left out.
fn end(solid: &mut Solid, radius: f64, height: f64, facing_up: bool, radial_segments: u32) {
  if radius <= 0.0 {
    return;
  }

  let normal = [0.0, if facing_up { 1.0 } else { -1.0 }, 0.0];
  let centre = solid.corner([0.0, height, 0.0], normal);
  let rim: Vec<u32> = (0..=radial_segments)
    .map(|segment| {
      let turn = f64::from(segment) / f64::from(radial_segments) * TAU;
      let (sin, cos) = turn.sin_cos();

      solid.corner([radius * sin, height, radius * cos], normal)
    })
    .collect();

  for pair in rim.windows(2) {
    // The rim runs counter-clockwise seen from above, so the lower end is wound backward.
    solid.triangles.push(if facing_up {
      [centre, pair[0], pair[1]]
    } else {
      [centre, pair[1], pair[0]]
    });
  }
}

/// A cylinder standing on end, `height` tall, `top_radius` across at the top and
/// `bottom_radius` at the bottom, with `radial_segments` faces round it and both ends
/// closed. A top of no radius makes a cone.
pub(super) fn cylinder(
  top_radius: f64,
  bottom_radius: f64,
  height: f64,
  radial_segments: u32,
) -> Solid {
  let half = height * 0.5;
  // The side leans outward toward the wider end: its normal is level for a true cylinder
  // and tips up by the slope where the bottom is wider.
  let slope = bottom_radius - top_radius;
  let length = height.hypot(slope);
  let (out, up) = (height / length, slope / length);
  let mut solid = Solid::default();

  lathe(
    &mut solid,
    &[[top_radius, half, out, up], [bottom_radius, -half, out, up]],
    radial_segments,
  );
  end(&mut solid, top_radius, half, true, radial_segments);
  end(&mut solid, bottom_radius, -half, false, radial_segments);

  solid
}
