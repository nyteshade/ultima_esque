//! What a stand-in for a whole crown is painted and lit as: the mean of what it stands
//! for.

use rules::color::Rgb;

use crate::math::Vec3;
use crate::mesh::Mesh;
use crate::number::{narrow, place};

/// A face of a stand-in that looks down more steeply than this (as the upward part of
/// its normal) keeps its own normal: an underside lit from above would be lit through
/// the solid.
const UNDERSIDE: f64 = -0.2;

/// The colour of `mesh` taken over its area: each triangle's corners' mean colour,
/// weighted by the triangle's area. What a coarser stand-in for everything in the mesh
/// is painted, so that it is neither brighter nor darker than what it replaces. Black
/// for a mesh of no area.
pub(in crate::prop::tree) fn mean_colour(mesh: &Mesh) -> Rgb {
  let (mut sum, mut area) = ([0.0; 3], 0.0);

  for triangle in mesh.indices.as_chunks::<3>().0 {
    let corners = triangle.map(|corner| mesh.vertices.get(place(corner)));
    let [Some(a), Some(b), Some(c)] = corners else {
      continue;
    };
    let point = |vertex: &crate::mesh::Vertex| {
      let [x, y, z] = vertex.position.map(f64::from);

      Vec3::new(x, y, z)
    };
    let size = (point(b) - point(a)).cross(point(c) - point(a)).length() / 2.0;

    for (channel, total) in sum.iter_mut().enumerate() {
      *total += size
        * (f64::from(a.color[channel]) + f64::from(b.color[channel]) + f64::from(c.color[channel]))
        / 3.0;
    }

    area += size;
  }

  if area <= 0.0 {
    return [0.0; 3];
  }

  sum.map(|total| total / area)
}

/// Gives every corner of `mesh` from number `from` on the lighting normal `lit` makes
/// of its place and its own normal: a solid that stands in for a crown of cards is lit
/// as the cards are, not as its own faces lie. Faces that look down keep their own
/// normals.
pub(in crate::prop::tree) fn light_as_leaves(
  mesh: &mut Mesh,
  from: usize,
  lit: impl Fn(Vec3, Vec3) -> Vec3,
) {
  for vertex in mesh.vertices.iter_mut().skip(from) {
    let [x, y, z] = vertex.normal.map(f64::from);

    if y < UNDERSIDE {
      continue;
    }

    let [px, py, pz] = vertex.position.map(f64::from);
    let leant = lit(Vec3::new(px, py, pz), Vec3::new(x, y, z)).unit_or(Vec3::Y);

    vertex.normal = [narrow(leant.x), narrow(leant.y), narrow(leant.z)];
  }
}
