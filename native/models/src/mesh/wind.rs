//! How much of the wind a part of a model feels.

use crate::math::Vec3;

/// How far a corner of a mesh is moved by the wind, as a weight from 0 (rooted) to 1
/// (a leaf at the top of the crown). A renderer multiplies its sway by the weight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wind {
  /// Does not move: stone, timber, a trunk's foot.
  Still,
  /// The same weight everywhere on the part.
  Even(f64),
  /// Nothing at `foot` metres up, everything at `top` metres up, growing as the square
  /// of the way between: a pole bends most at its tip, as a cantilever does.
  Rising {
    /// Height where the part is held fast, in metres.
    foot: f64,
    /// Height where it moves freely, in metres.
    top: f64,
  },
}

impl Wind {
  /// The weight at one point of the part, 0–1.
  #[must_use]
  pub fn weight_at(self, point: Vec3) -> f64 {
    match self {
      Self::Still => 0.0,
      Self::Even(weight) => weight.clamp(0.0, 1.0),
      Self::Rising { foot, top } => {
        let share = ((point.y - foot) / (top - foot).max(f64::MIN_POSITIVE)).clamp(0.0, 1.0);

        share * share
      }
    }
  }
}
