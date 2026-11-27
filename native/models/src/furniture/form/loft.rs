//! Rounded bodies: a skin drawn through a row of elliptical rings.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::math::Vec3;
use crate::number::{index, real};
use crate::shape::Shape;

use super::faced_out::faced_out;
use super::ring::Ring;

/// A half-axis shorter than this, in metres, makes a ring a single point: a thousandth
/// of a millimetre, far under anything furniture is built to.
const TO_A_POINT: f64 = 1e-6;

/// The fewest sides a ring may have and still enclose a volume.
const FEWEST_SIDES: usize = 3;

/// A closed body drawn through `rings` in order, each cut into `sides`: a limb, a
/// cushion, a sack, a jug. An end ring that has a size is capped flat; one that is a
/// point closes the body to a tip. Fewer than two rings give nothing.
pub(in crate::furniture) fn loft(rings: &[Ring], sides: usize) -> Shape {
  let sides = sides.max(FEWEST_SIDES);
  let mut shape = Shape::new();

  if rings.len() < 2 {
    return shape;
  }

  let starts: Vec<(u32, bool)> = rings
    .iter()
    .map(|ring| {
      let start = index(shape.points.len());

      if ring.across.length() < TO_A_POINT || ring.up.length() < TO_A_POINT {
        shape.point(ring.center);

        return (start, false);
      }

      for side in 0..sides {
        let (sin, cos) = (TAU * real(side) / real(sides)).sin_cos();

        shape.point(ring.center + ring.across * cos + ring.up * sin);
      }

      (start, true)
    })
    .collect();
  let at = |ring: (u32, bool), side: usize| ring.0 + if ring.1 { index(side % sides) } else { 0 };

  for pair in starts.windows(2) {
    for side in 0..sides {
      shape.quad(
        at(pair[0], side),
        at(pair[0], side + 1),
        at(pair[1], side + 1),
        at(pair[1], side),
      );
    }
  }

  let ends = [
    (rings.first(), starts.first(), false),
    (rings.last(), starts.last(), true),
  ];

  for (ring, start, last) in ends {
    let (Some(ring), Some(&start)) = (ring, start) else {
      continue;
    };

    if !start.1 {
      continue;
    }

    let middle = shape.point(ring.center);

    for side in 0..sides {
      if last {
        shape.triangle(middle, at(start, side), at(start, side + 1));
      } else {
        shape.triangle(middle, at(start, side + 1), at(start, side));
      }
    }
  }

  faced_out(shape)
}

/// The rings of a body that runs through `stations`, each (middle, half-width,
/// half-height) in metres, with its width along `across` and its height along `up` (both
/// one metre long), and each end rounded off in `ends` steps like the end of a bolster.
/// Fewer than two stations give nothing.
pub(in crate::furniture) fn rounded(
  stations: &[(Vec3, f64, f64)],
  across: Vec3,
  up: Vec3,
  ends: usize,
) -> Vec<Ring> {
  let (Some(&first), Some(&last)) = (stations.first(), stations.last()) else {
    return Vec::new();
  };

  if stations.len() < 2 {
    return Vec::new();
  }

  let ends = ends.max(1);
  let heading = (last.0 - first.0).unit_or(Vec3::Y);
  // One ring of a rounded end: `step` of `ends` of the way round from the body to the
  // tip, standing off along `outward`.
  let dome = |station: (Vec3, f64, f64), outward: Vec3, step: usize| {
    let (sin, cos) = (FRAC_PI_2 * real(step) / real(ends)).sin_cos();
    let center = station.0 + outward * (station.1.min(station.2) * sin);

    if step == ends {
      Ring::tip(center)
    } else {
      Ring {
        center,
        across: across * (station.1 * cos),
        up: up * (station.2 * cos),
      }
    }
  };
  let mut rings: Vec<Ring> = (1..=ends)
    .rev()
    .map(|step| dome(first, -heading, step))
    .collect();

  rings.extend(
    stations
      .iter()
      .map(|&(center, half_width, half_height)| Ring {
        center,
        across: across * half_width,
        up: up * half_height,
      }),
  );
  rings.extend((1..=ends).map(|step| dome(last, heading, step)));
  rings
}
