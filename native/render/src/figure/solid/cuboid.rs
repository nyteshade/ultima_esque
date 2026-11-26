//! A box.

use super::solid::Solid;

/// The six faces of a box: the axis each faces along (0 x, 1 y, 2 z) and which way, then the
/// two axes its corners run along, chosen so that going round them is counter-clockwise seen
/// from outside.
const FACES: [(usize, f64, usize, usize); 6] = [
  (0, 1.0, 1, 2),
  (0, -1.0, 2, 1),
  (1, 1.0, 2, 0),
  (1, -1.0, 0, 2),
  (2, 1.0, 0, 1),
  (2, -1.0, 1, 0),
];

/// The corners of one face, as steps of half the box along the face's two axes, going
/// round counter-clockwise.
const ROUND: [(f64, f64); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];

/// A box `width` along x, `height` along y and `depth` along z, each face with its own four
/// corners so that its edges are sharp.
pub(super) fn cuboid(width: f64, height: f64, depth: f64) -> Solid {
  let half = [width * 0.5, height * 0.5, depth * 0.5];
  let mut solid = Solid::default();

  for (facing, way, first, second) in FACES {
    let mut normal = [0.0; 3];

    normal[facing] = way;

    let corners = ROUND.map(|(a, b)| {
      let mut position = [0.0; 3];

      position[facing] = way * half[facing];
      position[first] = a * half[first];
      position[second] = b * half[second];

      solid.corner(position, normal)
    });

    solid.triangles.push([corners[0], corners[1], corners[2]]);
    solid.triangles.push([corners[0], corners[2], corners[3]]);
  }

  solid
}
