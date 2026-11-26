//! A rectangle of paved ground, square to its settlement.

/// A rectangle of paved ground in a settlement's own space, square to its axes: from
/// `west` to `east` along x and from `north` to `south` along z, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PavedRect {
  /// Its least x.
  west: f64,
  /// Its greatest x.
  east: f64,
  /// Its least z.
  north: f64,
  /// Its greatest z.
  south: f64,
}

impl PavedRect {
  /// The rectangle `width` by `depth` metres with its middle at (`x`, `z`).
  pub(super) fn about(x: f64, z: f64, width: f64, depth: f64) -> Self {
    Self {
      west: x - width / 2.0,
      east: x + width / 2.0,
      north: z - depth / 2.0,
      south: z + depth / 2.0,
    }
  }

  /// Its middle's x and z, its width and its depth.
  pub(super) fn middle_and_size(&self) -> (f64, f64, f64, f64) {
    (
      (self.west + self.east) / 2.0,
      (self.north + self.south) / 2.0,
      self.east - self.west,
      self.south - self.north,
    )
  }

  /// What is left of the rectangle when `other` is laid over it: up to four rectangles
  /// that together cover everything of this one that `other` does not. Two paved ways
  /// that cross are then laid side by side, not one through the other.
  pub(super) fn less(&self, other: &Self) -> Vec<Self> {
    let apart = other.east <= self.west
      || other.west >= self.east
      || other.south <= self.north
      || other.north >= self.south;

    if apart {
      return vec![*self];
    }

    // The strips to the west and east of `other` run the whole depth; those to the
    // north and south only between them.
    let (west, east) = (other.west.max(self.west), other.east.min(self.east));
    let pieces = [
      Self {
        east: west,
        ..*self
      },
      Self {
        west: east,
        ..*self
      },
      Self {
        west,
        east,
        south: other.north.max(self.north),
        ..*self
      },
      Self {
        west,
        east,
        north: other.south.min(self.south),
        ..*self
      },
    ];

    pieces
      .into_iter()
      .filter(|piece| piece.east > piece.west && piece.south > piece.north)
      .collect()
  }
}
