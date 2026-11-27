//! The plain mesh: corners and the triangles that join them.

use crate::math::{Frame, Vec3};
use crate::number::{index, narrow, place};

use super::bounds::Bounds;
use super::vertex::Vertex;

/// A triangle mesh: a list of corners and, three at a time, the corners each triangle
/// joins, counter-clockwise seen from outside.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mesh {
  /// Every corner.
  pub vertices: Vec<Vertex>,
  /// Three positions in `vertices` per triangle.
  pub indices: Vec<u32>,
}

impl Mesh {
  /// A mesh with nothing in it.
  #[must_use]
  pub fn new() -> Self {
    Self::default()
  }

  /// How many triangles the mesh has.
  #[must_use]
  pub fn triangle_count(&self) -> usize {
    self.indices.len() / CORNERS
  }

  /// True when the mesh has no triangles.
  #[must_use]
  pub fn is_empty(&self) -> bool {
    self.indices.is_empty()
  }

  /// Adds every corner and triangle of `other`, where it is.
  pub fn append(&mut self, other: &Self) {
    let first = self.vertices.len();

    self.vertices.extend_from_slice(&other.vertices);
    self.indices.extend(
      other
        .indices
        .iter()
        .map(|&corner| index(first + place(corner))),
    );
  }

  /// Adds every corner and triangle of `other`, placed by `frame`. Normals are carried by
  /// the placement's cofactors, so a stretch that is not even keeps them square to the
  /// surface; a mirroring placement reverses each triangle so it still faces out.
  pub fn append_placed(&mut self, other: &Self, frame: &Frame) {
    let first = self.vertices.len();
    let cofactors = [
      frame.y.cross(frame.z),
      frame.z.cross(frame.x),
      frame.x.cross(frame.y),
    ];
    let mirrored = frame.mirrors();

    self.vertices.extend(other.vertices.iter().map(|vertex| {
      let [x, y, z] = vertex.position.map(f64::from);
      let [nx, ny, nz] = vertex.normal.map(f64::from);
      let position = frame.point(Vec3::new(x, y, z));
      let turned = cofactors[0] * nx + cofactors[1] * ny + cofactors[2] * nz;
      let normal = if mirrored { -turned } else { turned }.unit_or(Vec3::Y);
      let [ax, ay, az] = vertex.along.map(f64::from);
      let along = frame.direction(Vec3::new(ax, ay, az)).unit_or(Vec3::ZERO);

      Vertex {
        position: [narrow(position.x), narrow(position.y), narrow(position.z)],
        normal: [narrow(normal.x), narrow(normal.y), narrow(normal.z)],
        along: [narrow(along.x), narrow(along.y), narrow(along.z)],
        ..*vertex
      }
    }));

    for triangle in other.indices.as_chunks::<CORNERS>().0 {
      let [a, b, c] = [triangle[0], triangle[1], triangle[2]].map(|corner| first + place(corner));
      let wound = if mirrored { [a, c, b] } else { [a, b, c] };

      self.indices.extend(wound.map(index));
    }
  }

  /// The box the mesh fits in, or `None` for a mesh with no corners.
  #[must_use]
  pub fn bounds(&self) -> Option<Bounds> {
    let first = self.vertices.first()?.position.map(f64::from);
    let mut bounds = Bounds {
      min: first,
      max: first,
    };

    for vertex in &self.vertices {
      for (axis, &value) in vertex.position.iter().enumerate() {
        bounds.min[axis] = bounds.min[axis].min(f64::from(value));
        bounds.max[axis] = bounds.max[axis].max(f64::from(value));
      }
    }

    Some(bounds)
  }

  /// The three corners of each triangle, as points. A triangle that names a corner the
  /// mesh does not have is left out; [`Mesh::faults`] reports it.
  pub fn triangles(&self) -> impl Iterator<Item = [Vec3; 3]> + '_ {
    self
      .indices
      .as_chunks::<CORNERS>()
      .0
      .iter()
      .filter_map(|triangle| {
        let corner = |at: usize| {
          let [x, y, z] = self
            .vertices
            .get(place(triangle[at]))?
            .position
            .map(f64::from);

          Some(Vec3::new(x, y, z))
        };

        Some([corner(0)?, corner(1)?, corner(2)?])
      })
  }
}

/// Corners of a triangle.
pub(super) const CORNERS: usize = 3;
