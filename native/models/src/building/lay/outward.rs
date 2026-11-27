//! Turning a closed shape so that it faces out.

use crate::shape::Shape;

/// The closed `shape` with its triangles wound to face out, whichever way it was built:
/// a shape that encloses a negative volume is turned inside out. Builders that carry a
/// box through a mapping (round a tower, up a roof slope) need not then know whether the
/// mapping mirrors.
pub(in super::super) fn outward(shape: Shape) -> Shape {
  let volume: f64 = shape.corners().map(|[a, b, c]| a.dot(b.cross(c))).sum();

  if volume < 0.0 {
    shape.inside_out()
  } else {
    shape
  }
}
