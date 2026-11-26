//! Boxes.

use crate::math::Vec3;

use super::shape::Shape;

/// The six faces of a box, each as four corners counter-clockwise seen from outside. A
/// corner's number has bit 0 set at the high x end, bit 1 at the high y end and bit 2 at
/// the high z end. In order: low x, high x, low y, high y, low z, high z.
pub(super) const BOX_FACES: [[u32; 4]; 6] = [
  [0, 4, 6, 2],
  [1, 3, 7, 5],
  [0, 1, 5, 4],
  [2, 6, 7, 3],
  [0, 2, 3, 1],
  [4, 5, 7, 6],
];

/// Corners of a box.
pub(super) const BOX_CORNERS: u32 = 8;

/// A closed box between two opposite corners, `low` having the lesser x, y and z.
#[must_use]
pub fn cuboid(low: Vec3, high: Vec3) -> Shape {
  let mut shape = Shape::new();

  for corner in 0..BOX_CORNERS {
    let pick = |bit: u32, low: f64, high: f64| if corner >> bit & 1 == 1 { high } else { low };

    shape.point(Vec3::new(
      pick(0, low.x, high.x),
      pick(1, low.y, high.y),
      pick(2, low.z, high.z),
    ));
  }

  for [a, b, c, d] in BOX_FACES {
    shape.quad(a, b, c, d);
  }

  shape
}

/// A closed box `width` (x) by `height` (y) by `depth` (z) metres, standing on y = 0 with
/// its middle over the origin.
#[must_use]
pub fn block(width: f64, height: f64, depth: f64) -> Shape {
  cuboid(
    Vec3::new(-width / 2.0, 0.0, -depth / 2.0),
    Vec3::new(width / 2.0, height, depth / 2.0),
  )
}
