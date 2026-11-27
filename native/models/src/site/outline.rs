//! The outline of a building's walls on a settlement's ground.

use super::patch::Patch;

/// A building's outline over its walls where it stands: a rectangle square to the
/// settlement's axes, or a circle for a round tower.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Outline {
  /// A rectangle.
  Rect(Patch),
  /// A circle: its middle (x, z) and its radius, in metres.
  Round {
    /// Metres east of the settlement's middle.
    x: f64,
    /// Metres south of it.
    z: f64,
    /// Its radius.
    radius: f64,
  },
}

impl Outline {
  /// How far apart the two outlines stand, in metres; negative when they overlap, by
  /// about how much.
  pub(super) fn apart(&self, other: &Self) -> f64 {
    match (self, other) {
      (Self::Rect(a), Self::Rect(b)) => {
        let (across, along) = (
          (a.west - b.east).max(b.west - a.east),
          (a.north - b.south).max(b.north - a.south),
        );

        if across > 0.0 && along > 0.0 {
          across.hypot(along)
        } else {
          across.max(along)
        }
      }
      (Self::Rect(patch), Self::Round { x, z, radius })
      | (Self::Round { x, z, radius }, Self::Rect(patch)) => {
        let (across, along) = (
          (patch.west - x).max(x - patch.east),
          (patch.north - z).max(z - patch.south),
        );
        let off = if across > 0.0 && along > 0.0 {
          across.hypot(along)
        } else {
          across.max(along)
        };

        off - radius
      }
      (
        Self::Round { x, z, radius },
        Self::Round {
          x: other_x,
          z: other_z,
          radius: other_radius,
        },
      ) => (x - other_x).hypot(z - other_z) - radius - other_radius,
    }
  }
}
