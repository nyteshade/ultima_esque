//! One hinge of a living thing.

use crate::math::Vec3;

/// One hinge of a living thing, or the body every other hangs from. A renderer turns each
/// bone about its pivot by the angles a pose gives it, inside the frame of the bone it
/// hangs from, and moves every corner of the mesh with the bone the corner is hung on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bone {
  /// The bone this one hangs from, as its place in the list; `None` for the first, the
  /// body, which stands on the ground.
  pub parent: Option<usize>,
  /// Where the hinge is, in metres from the pivot of the bone it hangs from (from the
  /// thing's own origin for the body): x to its +x side, y up, z the way it faces.
  pub pivot: Vec3,
}

impl Bone {
  /// The body: the bone everything else hangs from, at the thing's origin.
  pub const BODY: Self = Self {
    parent: None,
    pivot: Vec3::ZERO,
  };

  /// A bone hung from `parent` with its hinge at `pivot` metres from that bone's own.
  #[must_use]
  pub const fn from(parent: usize, pivot: Vec3) -> Self {
    Self {
      parent: Some(parent),
      pivot,
    }
  }
}
