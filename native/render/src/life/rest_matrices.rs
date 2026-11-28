//! Where a pose puts each bone, for corners given in the thing's own space at rest.

use glam::{Mat4, Vec3};
use models::{Bone, rest_offsets};

use super::bone_matrices::bone_matrices;
use super::living::LivingPose;
use crate::narrow::narrow;

/// For each of `bones`, in their order, the matrix that takes a point given in the thing's
/// own space as it stands at rest to where the pose puts it: standing on y = 0, facing +z,
/// in metres.
///
/// A corner of a mesh is given from its bone's pivot, so its place at rest is that plus the
/// bone's offset ([`rest_offsets`]). This matrix is the bone's posed matrix with that
/// offset taken back out, so it lands the corner where the bone's own matrix would have
/// landed it. A corner that follows two bones is blended between the two matrices, which
/// is why the corners are sent in one space rather than each in its own bone's.
#[must_use]
pub fn rest_matrices(bones: &[Bone], pose: &LivingPose) -> Vec<Mat4> {
  let rest = rest_offsets(bones);

  bone_matrices(bones, pose)
    .iter()
    .enumerate()
    .map(|(at, posed)| {
      let offset = rest.get(at).copied().unwrap_or_default();

      *posed
        * Mat4::from_translation(Vec3::new(
          narrow(-offset.x),
          narrow(-offset.y),
          narrow(-offset.z),
        ))
    })
    .collect()
}
