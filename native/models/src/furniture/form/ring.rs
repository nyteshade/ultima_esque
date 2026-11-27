//! One cross-section of a lofted body.

use crate::math::Vec3;

/// One cross-section of a lofted body: an ellipse about `center` whose two half-axes
/// are the vectors `across` and `up`, in metres. A ring with no size is a point: the
/// tip a body closes to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::furniture) struct Ring {
  /// The middle of the section.
  pub(in crate::furniture) center: Vec3,
  /// Half the section's width, as a vector.
  pub(in crate::furniture) across: Vec3,
  /// Half the section's height, as a vector.
  pub(in crate::furniture) up: Vec3,
}

impl Ring {
  /// The point `center`: the tip of a body.
  pub(in crate::furniture) fn tip(center: Vec3) -> Self {
    Self {
      center,
      across: Vec3::ZERO,
      up: Vec3::ZERO,
    }
  }
}
