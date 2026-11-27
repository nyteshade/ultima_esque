//! Splitting one skin into the pieces that take different paints.

use crate::math::Vec3;
use crate::number::place;
use crate::shape::Shape;

/// The triangles of `shape` sorted into `classes` shapes by `class_of`, which is given
/// each triangle's place in the shape and its three points and says which piece it belongs to (a number at or past
/// `classes` goes in the last). Points on a boundary are in both pieces at the same
/// place, so a closed skin is still closed once every piece is painted into one mesh.
pub(super) fn parted(
  shape: &Shape,
  classes: usize,
  class_of: impl Fn(usize, [Vec3; 3]) -> usize,
) -> Vec<Shape> {
  let mut pieces = vec![Shape::new(); classes];
  let mut slots = vec![vec![u32::MAX; shape.points.len()]; classes];

  for (at, triangle) in shape.triangles.iter().enumerate() {
    let corners = triangle.map(|corner| shape.points.get(place(corner)).copied());
    let [Some(a), Some(b), Some(c)] = corners else {
      continue;
    };
    let class = class_of(at, [a, b, c]).min(classes.saturating_sub(1));
    let (Some(piece), Some(slot)) = (pieces.get_mut(class), slots.get_mut(class)) else {
      continue;
    };
    let mut carried = [0_u32; 3];

    for ((corner, point), kept) in triangle.iter().zip([a, b, c]).zip(&mut carried) {
      if let Some(known) = slot.get_mut(place(*corner)) {
        if *known == u32::MAX {
          *known = piece.point(point);
        }

        *kept = *known;
      }
    }

    piece.triangle(carried[0], carried[1], carried[2]);
  }

  pieces
}
