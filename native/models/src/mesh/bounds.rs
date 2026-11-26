//! The box a mesh fits in.

/// The smallest box, square to the axes, that holds every corner of a mesh, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
  /// The least x, y and z of any corner.
  pub min: [f64; 3],
  /// The greatest x, y and z of any corner.
  pub max: [f64; 3],
}

impl Bounds {
  /// Width (x), height (y) and depth (z) of the box, in metres.
  #[must_use]
  pub fn size(&self) -> [f64; 3] {
    [
      self.max[0] - self.min[0],
      self.max[1] - self.min[1],
      self.max[2] - self.min[2],
    ]
  }

  /// The smallest box that holds both.
  #[must_use]
  pub fn joined(&self, other: &Self) -> Self {
    Self {
      min: [
        self.min[0].min(other.min[0]),
        self.min[1].min(other.min[1]),
        self.min[2].min(other.min[2]),
      ],
      max: [
        self.max[0].max(other.max[0]),
        self.max[1].max(other.max[1]),
        self.max[2].max(other.max[2]),
      ],
    }
  }
}
