//! How one bone of a living thing is turned for a frame.

/// How one bone is turned, moved and stretched for a frame, from where it rests. The
/// angles are applied as three.js applies a `rotation` of that x, y and z (order `XYZ`):
/// about z first, then y, then x.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoneTurn {
  /// Turns about the bone's own x, y and z, in radians.
  pub angles: [f64; 3],
  /// How far the bone's pivot is moved from where it rests, in metres in its parent's
  /// frame: the bob of a stride, the drop into a seat.
  pub shift: [f64; 3],
  /// How much the bone and all that hangs from it is stretched along its own x, y and z:
  /// 1 is as built.
  pub stretch: [f64; 3],
}

impl BoneTurn {
  /// A bone as it rests.
  pub const REST: Self = Self {
    angles: [0.0; 3],
    shift: [0.0; 3],
    stretch: [1.0; 3],
  };

  /// A bone turned `angle` radians about its own x: a leg swung, a neck lowered.
  #[must_use]
  pub const fn about_x(angle: f64) -> Self {
    Self {
      angles: [angle, 0.0, 0.0],
      ..Self::REST
    }
  }

  /// A bone turned `angle` radians about its own y: a fish's tail.
  #[must_use]
  pub const fn about_y(angle: f64) -> Self {
    Self {
      angles: [0.0, angle, 0.0],
      ..Self::REST
    }
  }

  /// A bone turned `angle` radians about its own z: a wing raised.
  #[must_use]
  pub const fn about_z(angle: f64) -> Self {
    Self {
      angles: [0.0, 0.0, angle],
      ..Self::REST
    }
  }

  /// A bone stretched along its own three axes: a flame flaring.
  #[must_use]
  pub const fn stretched(stretch: [f64; 3]) -> Self {
    Self {
      stretch,
      ..Self::REST
    }
  }
}
