//! Shapes made by carrying an outline along a path: beams, branches, ropes, rings.

use std::f64::consts::TAU;

use crate::math::Vec3;
use crate::number::{index, real};

use super::outline::{circle_outline, counter_clockwise, triangulate};
use super::shape::Shape;

/// A scale under this brings a station of a sweep to a single point: the tip of a branch.
const TO_A_POINT: f64 = 1e-6;

/// One stop along a swept path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Station {
  /// Where the outline's origin is carried to, in metres.
  pub at: Vec3,
  /// How much the outline is scaled here. Zero brings it to a point.
  pub scale: f64,
}

/// A closed shape made by carrying a flat `outline` along `stations`. The outline is a
/// list of (side, up) points in metres, in either direction, that does not cross itself;
/// it is held square to
/// the path, its "up" kept as near `up` as the path allows, so a path that bends gently
/// does not twist it. The ends are capped, or come to a point where a station's scale is
/// zero. With `loops` the last station joins back to the first and there are no ends.
/// Give a curve enough stations: at a sharp corner the outline is not mitred.
#[must_use]
pub fn sweep(outline: &[(f64, f64)], stations: &[Station], up: Vec3, loops: bool) -> Shape {
  let mut shape = Shape::new();
  let count = stations.len();

  if count < 2 || outline.len() < 2 {
    return shape;
  }

  // The sides below are wound for an outline that runs counter-clockwise.
  let outline = &counter_clockwise(outline)[..];

  let around = index(outline.len());
  let mut held_up = up;
  let rings: Vec<(u32, bool)> = (0..count)
    .map(|at| {
      let before = if at > 0 {
        at - 1
      } else if loops {
        count - 1
      } else {
        0
      };
      let after = if at + 1 < count {
        at + 1
      } else if loops {
        0
      } else {
        at
      };
      let forward = (stations[after].at - stations[before].at).unit_or(Vec3::Y);
      let start = index(shape.points.len());

      // Carry "up" along: square it to the new direction and keep going.
      held_up = (held_up - forward * held_up.dot(forward)).unit_or(forward.any_square());

      if stations[at].scale <= TO_A_POINT {
        shape.point(stations[at].at);

        return (start, false);
      }

      let aside = held_up.cross(forward);

      for &(side, lift) in outline {
        shape.point(stations[at].at + (aside * side + held_up * lift) * stations[at].scale);
      }

      (start, true)
    })
    .collect();
  let corner = |ring: (u32, bool), step: u32| ring.0 + if ring.1 { step % around } else { 0 };
  let caps = triangulate(outline);

  for at in 0..if loops { count } else { count - 1 } {
    let (near, far) = (rings[at], rings[(at + 1) % count]);

    for step in 0..around {
      shape.quad(
        corner(near, step),
        corner(near, step + 1),
        corner(far, step + 1),
        corner(far, step),
      );
    }
  }

  if !loops {
    let (first, last) = (rings[0], rings[count - 1]);

    for [a, b, c] in caps {
      if first.1 {
        shape.triangle(first.0 + index(a), first.0 + index(c), first.0 + index(b));
      }

      if last.1 {
        shape.triangle(last.0 + index(a), last.0 + index(b), last.0 + index(c));
      }
    }
  }

  shape
}

/// A closed straight bar: a flat `outline` of (side, up) points carried from `from` to
/// `to`, with its "up" kept as near `up` as it can be. A roof's cross-section run along
/// its ridge; a gable; a beam.
#[must_use]
pub fn prism(outline: &[(f64, f64)], from: Vec3, to: Vec3, up: Vec3) -> Shape {
  sweep(
    outline,
    &[
      Station {
        at: from,
        scale: 1.0,
      },
      Station { at: to, scale: 1.0 },
    ],
    up,
    false,
  )
}

/// A closed round tube along a path of (point, radius): a branch, a root, a rope. A
/// radius of zero at an end brings it to a point. `sides` is how many flat sides the
/// round has, at least three.
#[must_use]
pub fn tube(path: &[(Vec3, f64)], sides: usize) -> Shape {
  let stations: Vec<Station> = path
    .iter()
    .map(|&(at, scale)| Station { at, scale })
    .collect();
  let heading = match (path.first(), path.last()) {
    (Some(first), Some(last)) => (last.0 - first.0).unit_or(Vec3::Y),
    _ => Vec3::Y,
  };

  sweep(
    &circle_outline(1.0, sides.max(FEWEST_SIDES)),
    &stations,
    heading.any_square(),
    false,
  )
}

/// The fewest sides a tube may have and still enclose a volume.
const FEWEST_SIDES: usize = 3;

/// A closed ring lying flat about the origin: `radius` metres to the middle of its
/// thickness, `thickness` metres in radius, cut into `segments` round the ring and
/// `sides` round its thickness. A hoop on a barrel, a coil of rope.
#[must_use]
pub fn torus(radius: f64, thickness: f64, segments: usize, sides: usize) -> Shape {
  let segments = segments.max(FEWEST_SIDES);
  let stations: Vec<Station> = (0..segments)
    .map(|segment| {
      let angle = TAU * real(segment) / real(segments);

      Station {
        at: Vec3::new(radius * angle.cos(), 0.0, radius * angle.sin()),
        scale: 1.0,
      }
    })
    .collect();

  sweep(
    &circle_outline(thickness, sides.max(FEWEST_SIDES)),
    &stations,
    Vec3::Y,
    true,
  )
}
