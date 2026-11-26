//! Shapes turned on a lathe: cylinders, cones, capsules and any other profile spun about
//! the vertical axis.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::math::Vec3;
use crate::number::{index, real};

use super::shape::Shape;

/// The fewest sides a turned shape may have and still enclose a volume.
const FEWEST_SIDES: usize = 3;

/// A radius under this, in metres, is on the axis: the profile closes to a single point
/// there instead of a ring too small to have area.
const ON_AXIS: f64 = 1e-6;

/// A closed shape made by spinning a profile about the vertical axis. `profile` is a
/// list of (radius, height) in metres, travelled with the outside on the right: up the
/// outer side of the thing. An end that is off the axis is capped flat. A profile that
/// ends where it began (off the axis) is a closed ring, such as the wall of a well, and
/// gets no caps. `sides` is how many flat sides approximate the round, at least three.
#[must_use]
pub fn lathe(profile: &[(f64, f64)], sides: usize) -> Shape {
  let sides = sides.max(FEWEST_SIDES);
  let mut shape = Shape::new();
  let (Some(&first), Some(&last)) = (profile.first(), profile.last()) else {
    return shape;
  };
  let ring_closed = profile.len() > 2 && first == last && first.0 > ON_AXIS;
  let mut turned: Vec<(f64, f64)> = Vec::with_capacity(profile.len() + 2);

  if !ring_closed && first.0 > ON_AXIS {
    turned.push((0.0, first.1));
  }

  turned.extend_from_slice(if ring_closed {
    &profile[..profile.len() - 1]
  } else {
    profile
  });

  if !ring_closed && last.0 > ON_AXIS {
    turned.push((0.0, last.1));
  }

  // One ring of points per profile point; a point on the axis is a ring of one.
  let rings: Vec<(u32, bool)> = turned
    .iter()
    .map(|&(radius, height)| {
      let start = index(shape.points.len());

      if radius <= ON_AXIS {
        shape.point(Vec3::new(0.0, height, 0.0));

        return (start, false);
      }

      for side in 0..sides {
        let angle = TAU * real(side) / real(sides);

        shape.point(Vec3::new(
          radius * angle.cos(),
          height,
          radius * angle.sin(),
        ));
      }

      (start, true)
    })
    .collect();
  let bands = if ring_closed {
    rings.len()
  } else {
    rings.len() - 1
  };

  for band in 0..bands {
    let (lower, upper) = (rings[band], rings[(band + 1) % rings.len()]);
    let at = |ring: (u32, bool), side: usize| ring.0 + if ring.1 { index(side % sides) } else { 0 };

    for side in 0..sides {
      // A ring of one repeats its point, and `quad` drops the triangle that has no area.
      shape.quad(
        at(lower, side),
        at(upper, side),
        at(upper, side + 1),
        at(lower, side + 1),
      );
    }
  }

  shape
}

/// A closed tapering column standing on y = 0: `foot` metres in radius at the bottom and
/// `top` at the top. Either may be zero, which brings that end to a point.
#[must_use]
pub fn frustum(foot: f64, top: f64, height: f64, sides: usize) -> Shape {
  lathe(&[(foot, 0.0), (top, height)], sides)
}

/// A closed cylinder standing on y = 0.
#[must_use]
pub fn cylinder(radius: f64, height: f64, sides: usize) -> Shape {
  frustum(radius, radius, height, sides)
}

/// A closed cone standing on y = 0 with its point at the top.
#[must_use]
pub fn cone(radius: f64, height: f64, sides: usize) -> Shape {
  frustum(radius, 0.0, height, sides)
}

/// A closed cylinder with a rounded end at top and bottom, standing on y = 0 and
/// `height` metres tall in all (never less than a ball of the radius). `rings` is how
/// many bands each rounded end is cut into, at least one.
#[must_use]
pub fn capsule(radius: f64, height: f64, sides: usize, rings: usize) -> Shape {
  let rings = rings.max(1);
  let straight = (height - radius * 2.0).max(0.0);
  let mut profile = Vec::with_capacity(rings * 2 + 2);

  for ring in 0..=rings {
    let angle = FRAC_PI_2 * real(ring) / real(rings);

    profile.push((radius * angle.sin(), radius - radius * angle.cos()));
  }

  for ring in 0..=rings {
    let angle = FRAC_PI_2 * real(ring) / real(rings);

    profile.push((
      radius * angle.cos(),
      radius + straight + radius * angle.sin(),
    ));
  }

  if straight == 0.0 {
    // The two halves meet at the equator: keep one of the two equal points.
    profile.remove(rings);
  }

  lathe(&profile, sides)
}
