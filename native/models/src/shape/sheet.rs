//! Open sheets: a leaf, a frond, a strip of cloth. These have two faces and no inside, so
//! they go in a model's `sheets`, never its `solid`.

use crate::math::Vec3;
use crate::number::index;

use super::shape::Shape;

/// One flat four-sided sheet: from `origin`, `across` to one side and `along` to the
/// other. It faces along `across` × `along`.
#[must_use]
pub fn quad_sheet(origin: Vec3, across: Vec3, along: Vec3) -> Shape {
  let mut shape = Shape::new();
  let a = shape.point(origin);
  let b = shape.point(origin + across);
  let c = shape.point(origin + across + along);
  let d = shape.point(origin + along);

  shape.quad(a, b, c, d);
  shape
}

/// A strip that follows a line of stations, each a middle point and half the strip's
/// width as a vector: a blade of kelp, a frond, a pennant. Fewer than two stations give
/// nothing.
#[must_use]
pub fn ribbon(stations: &[(Vec3, Vec3)]) -> Shape {
  let mut shape = Shape::new();

  for &(middle, half) in stations {
    shape.point(middle - half);
    shape.point(middle + half);
  }

  for step in 1..stations.len() {
    let (near, far) = (index((step - 1) * 2), index(step * 2));

    shape.quad(near, near + 1, far + 1, far);
  }

  shape
}
