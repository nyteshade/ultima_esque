//! The colour a set of triangles shows from one side: what a stand-in is painted to
//! look like the rung it takes over from.

use rules::color::Rgb;

use crate::math::Vec3;
use crate::mesh::Mesh;
use crate::number::{place, real, whole};

/// The most cells the picture may have along a side: as in [`super::cover`], a bound
/// that a wild point cannot push past.
const MOST_CELLS: usize = 400;

/// A corner of a triangle as seen: (across, up, nearness) in metres, and its colour.
type Corner = ((f64, f64, f64), [f32; 3]);

/// The mean colour, in linear light and unlit, that `mesh` shows seen from the side
/// `toward` points to (one metre long, from the mesh toward the eye), taken on a grid
/// of square cells `cell` metres across: each covered cell shows the nearest triangle
/// over its middle, in that triangle's colour there. What shows is what is in front:
/// snow lying on a bough hides the needles under it, where [`super::mean_colour`]
/// would count them. Black for a mesh that covers nothing.
pub(in crate::prop::tree) fn seen_colour(mesh: &Mesh, toward: Vec3, cell: f64) -> Rgb {
  let across = if toward.y.abs() > 0.5 {
    Vec3::X
  } else {
    Vec3::Y.cross(toward).unit_or(Vec3::X)
  };
  let up = toward.cross(across);
  let point = |corner: u32| {
    mesh.vertices.get(place(corner)).map(|vertex| {
      let [x, y, z] = vertex.position.map(f64::from);
      let at = Vec3::new(x, y, z);

      ((at.dot(across), at.dot(up), at.dot(toward)), vertex.color)
    })
  };
  let triangles: Vec<[Corner; 3]> = mesh
    .indices
    .as_chunks::<3>()
    .0
    .iter()
    .filter_map(|&[a, b, c]| Some([point(a)?, point(b)?, point(c)?]))
    .collect();
  let (mut low, mut high) = (
    (f64::INFINITY, f64::INFINITY),
    (f64::NEG_INFINITY, f64::NEG_INFINITY),
  );

  for ((x, y, _), _) in triangles.iter().flatten() {
    low = (low.0.min(*x), low.1.min(*y));
    high = (high.0.max(*x), high.1.max(*y));
  }

  if !(low.0.is_finite() && high.0.is_finite()) || cell <= 0.0 {
    return [0.0; 3];
  }

  let columns = (whole((high.0 - low.0) / cell) + 1).min(MOST_CELLS);
  let rows = (whole((high.1 - low.1) / cell) + 1).min(MOST_CELLS);
  let mut shown: Vec<Option<(f64, Rgb)>> = vec![None; columns * rows];

  for [a, b, c] in &triangles {
    let flat = |((x, y, depth), _): &Corner| ((x - low.0) / cell, (y - low.1) / cell, *depth);
    let (p, q, r) = (flat(a), flat(b), flat(c));
    let area = (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);

    if area == 0.0 {
      continue;
    }

    let span =
      |least: f64, most: f64, cells: usize| (whole(least).min(cells), (whole(most) + 1).min(cells));
    let (left, right) = span(p.0.min(q.0).min(r.0), p.0.max(q.0).max(r.0), columns);
    let (near, far) = span(p.1.min(q.1).min(r.1), p.1.max(q.1).max(r.1), rows);

    for row in near..far {
      for column in left..right {
        let (x, y) = (real(column) + 0.5, real(row) + 0.5);
        let first = ((q.0 - x) * (r.1 - y) - (q.1 - y) * (r.0 - x)) / area;
        let second = ((r.0 - x) * (p.1 - y) - (r.1 - y) * (p.0 - x)) / area;
        let third = 1.0 - first - second;

        if first < 0.0 || second < 0.0 || third < 0.0 {
          continue;
        }

        let depth = p.2 * first + q.2 * second + r.2 * third;
        let color = [0, 1, 2].map(|channel| {
          f64::from(a.1[channel]) * first
            + f64::from(b.1[channel]) * second
            + f64::from(c.1[channel]) * third
        });
        let here = &mut shown[row * columns + column];

        if here.is_none_or(|(nearest, _)| depth > nearest) {
          *here = Some((depth, color));
        }
      }
    }
  }

  let (mut sum, mut count) = ([0.0; 3], 0_usize);

  for (_, color) in shown.iter().flatten() {
    for (total, channel) in sum.iter_mut().zip(color) {
      *total += channel;
    }

    count += 1;
  }

  if count == 0 {
    return [0.0; 3];
  }

  sum.map(|total| total / real(count))
}
