//! The checks that hold a mesh to being a real surface.

use crate::math::Vec3;
use crate::number::place;

use super::mesh::{CORNERS, Mesh};
use super::mesh_fault::MeshFault;

/// The least area a triangle may have, in square metres: a tenth of a millimetre square.
/// Anything smaller cannot be seen from any distance the avatar reaches and is taken for
/// a builder's mistake (a collapsed pole, a repeated breakpoint).
const LEAST_AREA: f64 = 1e-8;

/// How far a normal's length may be from one. Normals are stored as `f32`, whose
/// rounding of three parts is under a millionth; a thousandth catches a normal that was
/// never normalised without tripping on that rounding.
const UNIT_SLACK: f64 = 1e-3;

/// The position of a corner as a key that is equal exactly when two corners coincide:
/// the bits of its three parts, with negative zero folded into zero.
type PointKey = [u32; 3];

impl Mesh {
  /// Everything wrong with the mesh as a set of triangles: indices that name no corner,
  /// numbers that are not finite, normals that are not unit vectors and triangles with
  /// no area. Empty for a sound mesh. Use it on sheets (leaves, cloth), which are open.
  #[must_use]
  pub fn faults(&self) -> Vec<MeshFault> {
    let mut faults = Vec::new();

    if !self.indices.len().is_multiple_of(CORNERS) {
      faults.push(MeshFault::LooseIndices {
        indices: self.indices.len(),
      });
    }

    let stray: Vec<u32> = self
      .indices
      .iter()
      .copied()
      .filter(|&corner| place(corner) >= self.vertices.len())
      .collect();

    if let Some(&first) = stray.first() {
      faults.push(MeshFault::IndexOutOfRange {
        count: stray.len(),
        first,
      });
    }

    let corners = || self.vertices.iter().enumerate();
    let broken: Vec<usize> = corners()
      .filter(|(_, vertex)| {
        let numbers = vertex
          .position
          .iter()
          .chain(&vertex.normal)
          .chain(&vertex.color);

        !numbers.chain([&vertex.wind]).all(|value| value.is_finite())
      })
      .map(|(at, _)| at)
      .collect();
    let slack: Vec<usize> = corners()
      .filter(|(_, vertex)| {
        let [x, y, z] = vertex.normal.map(f64::from);

        (Vec3::new(x, y, z).length() - 1.0).abs() > UNIT_SLACK
      })
      .map(|(at, _)| at)
      .collect();
    let flat: Vec<usize> = self
      .triangles()
      .enumerate()
      .filter(|(_, [a, b, c])| (*b - *a).cross(*c - *a).length() / 2.0 < LEAST_AREA)
      .map(|(at, _)| at)
      .collect();

    if let Some(&first) = broken.first() {
      faults.push(MeshFault::NotFinite {
        count: broken.len(),
        first,
      });
    }

    if let Some(&first) = slack.first() {
      faults.push(MeshFault::NormalNotUnit {
        count: slack.len(),
        first,
      });
    }

    if let Some(&first) = flat.first() {
      faults.push(MeshFault::Degenerate {
        count: flat.len(),
        first,
      });
    }

    faults
  }

  /// Everything wrong with the mesh as a closed solid: all of [`Mesh::faults`], and also
  /// any edge not matched by the same edge run the other way (a hole, or neighbours
  /// wound against each other), any triangle whose normals point through it, and a
  /// volume that is not positive. Corners count as the same point when their positions
  /// are equal, whatever their normals and colours, so hard edges do not read as holes.
  /// A union of closed solids passes, even where they touch or overlap.
  #[must_use]
  pub fn closed_faults(&self) -> Vec<MeshFault> {
    let mut faults = self.faults();

    if !faults.is_empty() {
      return faults;
    }

    let mut edges: Vec<(PointKey, PointKey, i32)> = Vec::with_capacity(self.indices.len());
    let mut against = Vec::new();
    let mut volume = 0.0;

    for (at, triangle) in self.indices.as_chunks::<CORNERS>().0.iter().enumerate() {
      let vertices =
        [triangle[0], triangle[1], triangle[2]].map(|corner| self.vertices[place(corner)]);
      let keys = vertices.map(|vertex| vertex.position.map(|part| (part + 0.0).to_bits()));
      let [a, b, c] = vertices.map(|vertex| {
        let [x, y, z] = vertex.position.map(f64::from);

        Vec3::new(x, y, z)
      });
      let facing = (b - a).cross(c - a);

      volume += a.dot(b.cross(c)) / TETRAHEDRA_PER_BOX;

      if vertices.iter().any(|vertex| {
        let [x, y, z] = vertex.normal.map(f64::from);

        facing.dot(Vec3::new(x, y, z)) <= 0.0
      }) {
        against.push(at);
      }

      for corner in 0..CORNERS {
        let (from, to) = (keys[corner], keys[(corner + 1) % CORNERS]);

        edges.push(if from <= to {
          (from, to, 1)
        } else {
          (to, from, -1)
        });
      }
    }

    edges.sort_unstable();

    let unmatched: Vec<(PointKey, PointKey)> = edges
      .chunk_by(|a, b| (a.0, a.1) == (b.0, b.1))
      .filter(|same| same.iter().map(|edge| edge.2).sum::<i32>() != 0)
      .map(|same| (same[0].0, same[0].1))
      .collect();

    if let Some(&(from, to)) = unmatched.first() {
      faults.push(MeshFault::OpenEdge {
        count: unmatched.len(),
        first: [from.map(f32::from_bits), to.map(f32::from_bits)],
      });
    }

    if let Some(&first) = against.first() {
      faults.push(MeshFault::NormalAgainstWinding {
        count: against.len(),
        first,
      });
    }

    if !self.is_empty() && volume <= 0.0 {
      faults.push(MeshFault::InsideOut { volume });
    }

    faults
  }
}

/// A tetrahedron from the origin to a triangle has a sixth of the volume of the box its
/// three corners span, which the triple product gives.
const TETRAHEDRA_PER_BOX: f64 = 6.0;
