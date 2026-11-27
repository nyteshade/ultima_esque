//! The four ways a building's front can face.

use std::f64::consts::{FRAC_PI_2, PI};

/// The way a front faces: the side of a street a building looks out on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Facing {
  /// Toward +z, as every model is built.
  South,
  /// Toward +x.
  East,
  /// Toward -z.
  North,
  /// Toward -x.
  West,
}

impl Facing {
  /// How far a thing built facing south is turned to face this way, in radians.
  pub(super) fn turn(self) -> f64 {
    match self {
      Self::South => 0.0,
      Self::East => FRAC_PI_2,
      Self::North => PI,
      Self::West => -FRAC_PI_2,
    }
  }

  /// The opposite way.
  pub(super) fn back(self) -> Self {
    match self {
      Self::South => Self::North,
      Self::East => Self::West,
      Self::North => Self::South,
      Self::West => Self::East,
    }
  }

  /// The way to the left of this one, for someone looking this way.
  pub(super) fn left(self) -> Self {
    match self {
      Self::South => Self::East,
      Self::East => Self::North,
      Self::North => Self::West,
      Self::West => Self::South,
    }
  }

  /// The way to the right of this one, for someone looking this way.
  pub(super) fn right(self) -> Self {
    self.left().back()
  }
}
