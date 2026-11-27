//! A closed tube through a row of rings: the way a coat of thatch or a moulding that
//! changes along its length is built.

use crate::math::Vec3;
use crate::number::index;
use crate::shape::{Shape, triangulate};

use super::outward::outward;

/// A closed shape through `rings`, each the same number of points going the same way
/// round, joined ring to ring and capped at both ends. `first` and `last` are the end
/// rings laid flat, as (side, up) points in the same order, for the caps to be cut from.
/// Fewer than two rings, or rings of fewer than three points, give nothing.
pub(in super::super) fn loft(
  rings: &[Vec<Vec3>],
  first: &[(f64, f64)],
  last: &[(f64, f64)],
) -> Shape {
  let mut shape = Shape::new();
  let around = rings.first().map_or(0, Vec::len);

  if rings.len() < 2 || around < 3 || rings.iter().any(|ring| ring.len() != around) {
    return shape;
  }

  for ring in rings {
    for &point in ring {
      shape.point(point);
    }
  }

  let at = |ring: usize, point: usize| index(ring * around + point % around);

  for ring in 1..rings.len() {
    for point in 0..around {
      shape.quad(
        at(ring - 1, point),
        at(ring - 1, point + 1),
        at(ring, point + 1),
        at(ring, point),
      );
    }
  }

  // The sides run each ring's edges one way at the first ring and the other way at the
  // last, so the caps must run them back: against the ring's order at the first, with
  // it at the last. `triangulate` always answers counter-clockwise, which is the ring's
  // own order only when the flat ring itself runs counter-clockwise.
  for (ring, flat, with_order) in [(0, first, false), (rings.len() - 1, last, true)] {
    let doubled: f64 = (0..flat.len())
      .map(|point| {
        let (a, b) = (flat[point], flat[(point + 1) % flat.len()]);
        a.0 * b.1 - b.0 * a.1
      })
      .sum();
    let keep = (doubled > 0.0) == with_order;

    for [a, b, c] in triangulate(flat) {
      if keep {
        shape.triangle(at(ring, a), at(ring, b), at(ring, c));
      } else {
        shape.triangle(at(ring, a), at(ring, c), at(ring, b));
      }
    }
  }

  outward(shape)
}
