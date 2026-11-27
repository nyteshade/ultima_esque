//! Turning a closed shape the right way out.

use crate::shape::Shape;

/// The shape with its faces looking outward: as it is when it encloses a positive
/// volume, turned inside out when the volume is negative. A builder whose winding
/// depends on which way its caller's axes run uses this instead of asking the caller to
/// keep a hand rule.
pub(in crate::furniture) fn faced_out(shape: Shape) -> Shape {
  let volume: f64 = shape.corners().map(|[a, b, c]| a.dot(b.cross(c))).sum();

  if volume < 0.0 {
    shape.inside_out()
  } else {
    shape
  }
}
