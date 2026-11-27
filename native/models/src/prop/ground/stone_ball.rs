//! A ball cut as a cube blown round: the even skin a stone is shaped from.

use crate::math::Vec3;
use crate::number::real;
use crate::shape::Shape;

/// The six faces of a cube: each its outward direction and the two directions its grid
/// runs along, so that the first crossed with the second is the outward one.
const FACES: [(Vec3, Vec3, Vec3); 6] = [
  (Vec3::X, Vec3::Y, Vec3::Z),
  (Vec3::Y, Vec3::Z, Vec3::X),
  (Vec3::Z, Vec3::X, Vec3::Y),
  (Vec3::new(-1.0, 0.0, 0.0), Vec3::Z, Vec3::Y),
  (Vec3::new(0.0, -1.0, 0.0), Vec3::X, Vec3::Z),
  (Vec3::new(0.0, 0.0, -1.0), Vec3::Y, Vec3::X),
];

/// A closed ball of radius one about the origin: a cube of `cells` by `cells` squares to
/// a face, each point pushed out onto the sphere. Unlike a ball turned on a lathe it has
/// no poles where triangles crowd to a point, and unlike one cut from an icosahedron it
/// can be any fineness, so a stone's triangles follow the quality smoothly. The faces
/// do not share points along the cube's edges, but the points there coincide, so a skin
/// moved by a rule of position alone stays closed.
pub(super) fn cube_ball(cells: usize) -> Shape {
  let cells = cells.max(1);
  let mut shape = Shape::new();

  for (out, first, second) in FACES {
    let start = shape.points.len();

    for row in 0..=cells {
      for column in 0..=cells {
        // Even steps of angle, not of distance along the face, keep the squares near
        // one size all over the ball.
        let bend = |step: usize| {
          (std::f64::consts::FRAC_PI_4 * (2.0 * real(step) / real(cells) - 1.0)).tan()
        };

        shape.point((out + first * bend(column) + second * bend(row)).unit_or(out));
      }
    }

    for row in 0..cells {
      for column in 0..cells {
        let at =
          |row: usize, column: usize| crate::number::index(start + row * (cells + 1) + column);

        shape.quad(
          at(row, column),
          at(row, column + 1),
          at(row + 1, column + 1),
          at(row + 1, column),
        );
      }
    }
  }

  shape
}
