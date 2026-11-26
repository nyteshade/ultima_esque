//! A box with its edges planed off.

use crate::math::Vec3;

use super::block::BOX_CORNERS;
use super::shape::Shape;

/// The three axes of a box.
const AXES: u32 = 3;

/// A closed box `width` by `height` by `depth` metres, standing on y = 0 with its middle
/// over the origin, with every edge planed off by `bevel` metres: the worn arris of a
/// timber, a dressed stone or a table top. The bevel is held under half the smallest
/// side, so the faces never cross.
#[must_use]
pub fn bevel_block(width: f64, height: f64, depth: f64, bevel: f64) -> Shape {
  let half = Vec3::new(width / 2.0, height / 2.0, depth / 2.0);
  let bevel = bevel.clamp(0.0, half.x.min(half.y).min(half.z) * LARGEST_BEVEL_SHARE);
  let center = Vec3::new(0.0, half.y, 0.0);
  let mut shape = Shape::new();

  // Each corner of the box becomes three points, one on each face that met there:
  // point `corner * 3 + axis` lies on the face square to `axis`.
  for corner in 0..BOX_CORNERS {
    let sign = |bit: u32| if corner >> bit & 1 == 1 { 1.0 } else { -1.0 };

    for axis in 0..AXES {
      let inset =
        |bit: u32, extent: f64| sign(bit) * (extent - if bit == axis { 0.0 } else { bevel });

      shape.point(center + Vec3::new(inset(0, half.x), inset(1, half.y), inset(2, half.z)));
    }
  }

  let at = |corner: u32, axis: u32| corner * AXES + axis;

  for axis in 0..AXES {
    let (first, second) = ((axis + 1) % AXES, (axis + 2) % AXES);

    for end in 0..2 {
      // The face square to `axis` at this end: its four corners in turn.
      let base = end << axis;
      let ring =
        [0, 1 << first, 1 << first | 1 << second, 1 << second].map(|step| at(base | step, axis));

      face(&mut shape, &ring, center);
    }

    // The four edges that run along `axis`: each a strip between two faces.
    for side in 0..4_u32 {
      let low = (side & 1) << first | (side >> 1) << second;
      let high = low | 1 << axis;

      face(
        &mut shape,
        &[
          at(low, first),
          at(high, first),
          at(high, second),
          at(low, second),
        ],
        center,
      );
    }
  }

  for corner in 0..BOX_CORNERS {
    face(
      &mut shape,
      &[at(corner, 0), at(corner, 1), at(corner, 2)],
      center,
    );
  }

  shape
}

/// The bevel is held to this share of half the smallest side: just under all of it, so a
/// face keeps some width and no triangle collapses.
const LARGEST_BEVEL_SHARE: f64 = 0.95;

/// Adds one flat face of a convex solid as a fan, wound so that it faces away from
/// `center`.
fn face(shape: &mut Shape, ring: &[u32], center: Vec3) {
  let point = |at: usize| shape.points[crate::number::place(ring[at])];
  let outward = (point(1) - point(0))
    .cross(point(2) - point(0))
    .dot(point(0) - center)
    > 0.0;

  for step in 1..ring.len() - 1 {
    if outward {
      shape.triangle(ring[0], ring[step], ring[step + 1]);
    } else {
      shape.triangle(ring[0], ring[step + 1], ring[step]);
    }
  }
}
