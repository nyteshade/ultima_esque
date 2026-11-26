//! What can be wrong with a mesh.

/// One way a mesh fails to be a real surface. Each names how many places are wrong and
/// the first of them, so a failing test says where to look.
#[derive(Debug, Clone, PartialEq)]
pub enum MeshFault {
  /// The index list is not a whole number of triangles.
  LooseIndices {
    /// How many indices there are.
    indices: usize,
  },
  /// A triangle names a corner the mesh does not have.
  IndexOutOfRange {
    /// How many indices are out of range.
    count: usize,
    /// The first such index.
    first: u32,
  },
  /// A position, normal, colour or wind weight is infinite or not a number.
  NotFinite {
    /// How many corners are affected.
    count: usize,
    /// The first such corner.
    first: usize,
  },
  /// A normal is not one unit long.
  NormalNotUnit {
    /// How many corners are affected.
    count: usize,
    /// The first such corner.
    first: usize,
  },
  /// A triangle has no area: two of its corners coincide or all three lie on a line.
  Degenerate {
    /// How many triangles are affected.
    count: usize,
    /// The first such triangle.
    first: usize,
  },
  /// A closed mesh has an edge that is not matched by the same edge run the other way:
  /// a hole, or two neighbours wound against each other.
  OpenEdge {
    /// How many edges are unmatched.
    count: usize,
    /// The ends of the first such edge, in metres.
    first: [[f32; 3]; 2],
  },
  /// A triangle's normals point to the other side from the one it is wound to face.
  NormalAgainstWinding {
    /// How many triangles are affected.
    count: usize,
    /// The first such triangle.
    first: usize,
  },
  /// A closed mesh encloses no volume or a negative one: it is wound inside out.
  InsideOut {
    /// The volume enclosed, in cubic metres.
    volume: f64,
  },
}
