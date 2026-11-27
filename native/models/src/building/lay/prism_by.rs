//! A flat outline given thickness, anywhere.

use crate::math::Vec3;
use crate::shape::Shape;

use super::loft::loft;

/// A closed slab: the flat `outline` of (first, second) points carried through `depth`
/// (from, to) along a third measure, each corner placed by `place` (first, second,
/// third). A brace cut to a slant, a voussoir, a sill with a weathered top.
pub(in super::super) fn prism_by(
  outline: &[(f64, f64)],
  depth: (f64, f64),
  place: impl Fn(f64, f64, f64) -> Vec3,
) -> Shape {
  let ring = |third: f64| -> Vec<Vec3> {
    outline
      .iter()
      .map(|&(first, second)| place(first, second, third))
      .collect()
  };

  loft(&[ring(depth.0), ring(depth.1)], outline, outline)
}
