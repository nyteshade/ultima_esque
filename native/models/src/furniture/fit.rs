//! Making a lump fill the room it is given.

use crate::math::Vec3;
use crate::shape::Shape;

/// The shape stretched and moved so the box it fits in is exactly the box from `low` to
/// `high`: a lump, however its swellings fell, then takes up just the room planned for
/// it. An empty or flat shape is returned as it is.
pub(super) fn fitted(shape: Shape, low: Vec3, high: Vec3) -> Shape {
  let Some(&first) = shape.points.first() else {
    return shape;
  };
  let (mut least, mut most) = (first, first);

  for point in &shape.points {
    least = Vec3::new(
      least.x.min(point.x),
      least.y.min(point.y),
      least.z.min(point.z),
    );
    most = Vec3::new(
      most.x.max(point.x),
      most.y.max(point.y),
      most.z.max(point.z),
    );
  }

  let size = most - least;

  if size.x <= 0.0 || size.y <= 0.0 || size.z <= 0.0 {
    return shape;
  }

  let share = |value: f64, from: f64, span: f64| (value - from) / span;

  shape.bent(|point| {
    Vec3::new(
      low.x + (high.x - low.x) * share(point.x, least.x, size.x),
      low.y + (high.y - low.y) * share(point.y, least.y, size.y),
      low.z + (high.z - low.z) * share(point.z, least.z, size.z),
    )
  })
}
