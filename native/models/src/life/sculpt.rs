//! The few forms living things are shaped from, beyond the bare shapes: an egg (a ball
//! stretched along its three axes), a limb (a tube through points of given thickness), a
//! turned part placed and stretched, and a slab cut fine enough to be bent.

use crate::detail::Detail;
use crate::math::{Frame, Vec3};
use crate::number::real;
use crate::shape::{Shape, ball, lathe, tube};

/// How finely the largest balls of a living thing are cut up close: three cuts give
/// 1,280 triangles, round to the eye at arm's length; each level coarser cuts once less.
pub(super) const NEAR_CUTS: u32 = 3;

/// A ball of radius 1 stretched to `radii` metres along x, y and z and moved to `at`,
/// cut `cuts` times finer at the near level and one fewer at each coarser level.
#[must_use]
pub(super) fn egg(detail: &Detail, at: Vec3, radii: Vec3, cuts: u32) -> Shape {
  ball(1.0, detail.cuts(cuts)).placed(&Frame::IDENTITY.scaled(radii).moved(at))
}

/// As [`egg`], turned `angle` radians about `axis` before it is moved: an ear laid back,
/// a nose that points down.
#[must_use]
pub(super) fn tilted_egg(
  detail: &Detail,
  at: Vec3,
  radii: Vec3,
  axis: Vec3,
  angle: f64,
  cuts: u32,
) -> Shape {
  ball(1.0, detail.cuts(cuts)).placed(
    &Frame::IDENTITY
      .scaled(radii)
      .turned_about(axis, angle)
      .moved(at),
  )
}

/// A round limb through `path`, a list of (point, radius) in metres, with `sides` sides
/// round it up close and fewer as the level coarsens.
#[must_use]
pub(super) fn limb(detail: &Detail, path: &[(Vec3, f64)], sides: usize) -> Shape {
  tube(path, detail.sides(sides))
}

/// A part turned on a lathe from `profile` (radius, height) about the vertical, with
/// `sides` sides up close, then stretched by `stretch` and moved to `at`.
#[must_use]
pub(super) fn turned(
  detail: &Detail,
  profile: &[(f64, f64)],
  sides: usize,
  stretch: Vec3,
  at: Vec3,
) -> Shape {
  lathe(profile, detail.sides(sides)).placed(&Frame::IDENTITY.scaled(stretch).moved(at))
}

/// A closed slab `width` by `height` metres and `thickness` thick, standing in the plane
/// of x and y about the origin, its two broad faces cut into `across` by `down` squares so
/// that it can be bent (a cloak, an apron, a wing). Its edges are single strips.
#[must_use]
pub(super) fn slab(width: f64, height: f64, thickness: f64, across: usize, down: usize) -> Shape {
  let (across, down) = (across.max(1), down.max(1));
  let mut shape = Shape::new();
  let mut face = |z: f64| -> Vec<Vec<u32>> {
    (0..=down)
      .map(|row| {
        (0..=across)
          .map(|column| {
            shape.point(Vec3::new(
              width * (real(column) / real(across) - HALF),
              height * (real(row) / real(down) - HALF),
              z,
            ))
          })
          .collect()
      })
      .collect()
  };
  let front = face(thickness * HALF);
  let back = face(-thickness * HALF);

  for row in 0..down {
    for column in 0..across {
      let (a, b) = (front[row][column], front[row][column + 1]);
      let (c, d) = (front[row + 1][column + 1], front[row + 1][column]);

      shape.quad(a, b, c, d);

      let (a, b) = (back[row][column], back[row][column + 1]);
      let (c, d) = (back[row + 1][column + 1], back[row + 1][column]);

      shape.quad(a, d, c, b);
    }
  }

  // The rim: the two faces joined round their edge, counter-clockwise seen from outside.
  let rim: Vec<(usize, usize)> = (0..across)
    .map(|column| (0, column))
    .chain((0..down).map(|row| (row, across)))
    .chain((0..across).map(|column| (down, across - column)))
    .chain((0..down).map(|row| (down - row, 0)))
    .collect();

  for (at, &(row, column)) in rim.iter().enumerate() {
    let (next_row, next_column) = rim[(at + 1) % rim.len()];

    shape.quad(
      back[row][column],
      back[next_row][next_column],
      front[next_row][next_column],
      front[row][column],
    );
  }

  shape
}

/// The shape with its triangles facing out: a bend that swaps two axes or turns one
/// about mirrors the shape and leaves every triangle facing in, which the sign of the
/// volume the triangles enclose tells.
#[must_use]
pub(super) fn outward(shape: Shape) -> Shape {
  let volume: f64 = shape.corners().map(|[a, b, c]| a.dot(b.cross(c))).sum();

  if volume < 0.0 {
    shape.inside_out()
  } else {
    shape
  }
}

/// A flat wing, fin or membrane lying in the plane of x and z: from its root at the
/// origin out along +x for `span` metres, `chord` metres across at the root and
/// `tip_chord` at the tip, its middle line swept back by `sweep` metres at the tip and
/// raised by `rise` metres there, `thickness` thick. Cut `across` times along the span
/// and twice across, so it bends with its bone.
#[must_use]
pub(super) fn wing(
  span: f64,
  chord: f64,
  tip_chord: f64,
  sweep: f64,
  rise: f64,
  thickness: f64,
  across: usize,
) -> Shape {
  outward(slab(1.0, 1.0, thickness, across, 2).bent(|at| {
    // 0 at the root, 1 at the tip; the slab's height runs across the wing and its
    // thickness becomes the wing's.
    let out = at.x + HALF;
    let width = chord + (tip_chord - chord) * out;

    Vec3::new(
      span * out,
      rise * out * out + at.z,
      at.y * width - sweep * out * out,
    )
  }))
}

/// Half of a length.
const HALF: f64 = 0.5;
