//! A straight square rod between two points.

use crate::math::Vec3;
use crate::shape::{Shape, prism};

/// A straight rod between two points, `thick` metres square: a ligger on a thatched
/// ridge, a spar, a peg.
pub(in super::super) fn rod(from: Vec3, to: Vec3, thick: f64) -> Shape {
  let half = thick / 2.0;
  let up = if (to - from).unit_or(Vec3::Y).y.abs() > STEEP {
    Vec3::X
  } else {
    Vec3::Y
  };

  prism(
    &[(-half, -half), (half, -half), (half, half), (-half, half)],
    from,
    to,
    up,
  )
}

/// A rod steeper than this (as the upward part of its direction) is squared to east
/// instead of to up, which it runs too nearly along.
const STEEP: f64 = 0.9;
