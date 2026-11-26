//! The four outside walls of a building with a rectangular plan.

use std::f64::consts::{FRAC_PI_2, PI};

use crate::math::Vec3;

/// One of the four outside walls of a rectangular building, named for the way it faces.
/// The front, where the main door is, faces south (+z).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WallSide {
  /// Faces +z: the front.
  South,
  /// Faces +x.
  East,
  /// Faces -z: the back.
  North,
  /// Faces -x.
  West,
}

impl WallSide {
  /// The four walls, front first, going round by the east.
  pub const ALL: [Self; 4] = [Self::South, Self::East, Self::North, Self::West];

  /// The direction the wall faces, one metre long.
  #[must_use]
  pub fn outward(self) -> Vec3 {
    match self {
      Self::South => Vec3::Z,
      Self::East => Vec3::X,
      Self::North => -Vec3::Z,
      Self::West => -Vec3::X,
    }
  }

  /// The turn about the vertical, in radians, that carries south to the way the wall
  /// faces. Same values as `FACING` in `renderer/interiors/window.js`.
  #[must_use]
  pub fn facing(self) -> f64 {
    match self {
      Self::South => 0.0,
      Self::East => FRAC_PI_2,
      Self::North => PI,
      Self::West => -FRAC_PI_2,
    }
  }

  /// True for the two walls that run east–west (the front and the back), along which a
  /// place is given by its x.
  #[must_use]
  pub fn runs_along_x(self) -> bool {
    matches!(self, Self::South | Self::North)
  }

  /// The wall on the other side of the building.
  #[must_use]
  pub fn opposite(self) -> Self {
    match self {
      Self::South => Self::North,
      Self::East => Self::West,
      Self::North => Self::South,
      Self::West => Self::East,
    }
  }
}
