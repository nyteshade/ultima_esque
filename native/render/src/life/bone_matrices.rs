//! Where a pose puts each bone of a living thing.

use glam::{Mat4, Vec3};
use models::Bone;
use rules::character::FigurePose;

use super::bone_turn::BoneTurn;
use super::living::LivingPose;
use crate::figure::joint_transforms;
use crate::narrow::narrow;

/// For each of `bones`, in their order, the matrix that takes a point given from that
/// bone's pivot to the thing's own space: standing on y = 0, facing +z, in metres.
///
/// A bone's frame is its pivot, moved and turned and stretched by its turn, inside the
/// frame of the bone it hangs from. A person posed as the figure goes through the figure's
/// own `joint_transforms`, which its bones are the joints of.
#[must_use]
pub fn bone_matrices(bones: &[Bone], pose: &LivingPose) -> Vec<Mat4> {
  match pose {
    LivingPose::Figure(figure) => figure_matrices(bones, figure),
    LivingPose::Bones(turns) => {
      let mut placed: Vec<Mat4> = Vec::with_capacity(bones.len());

      for (at, bone) in bones.iter().enumerate() {
        let turn = turns.get(at).copied().unwrap_or(BoneTurn::REST);
        let [ax, ay, az] = turn.angles.map(narrow);
        let local = Mat4::from_translation(Vec3::new(
          narrow(bone.pivot.x + turn.shift[0]),
          narrow(bone.pivot.y + turn.shift[1]),
          narrow(bone.pivot.z + turn.shift[2]),
        )) * Mat4::from_rotation_x(ax)
          * Mat4::from_rotation_y(ay)
          * Mat4::from_rotation_z(az)
          * Mat4::from_scale(Vec3::from(turn.stretch.map(narrow)));
        let parent = bone
          .parent
          .and_then(|parent| placed.get(parent).copied())
          .unwrap_or(Mat4::IDENTITY);

        placed.push(parent * local);
      }

      placed
    }
  }
}

/// The figure's joints as a person's bones: `joint_transforms` for as many bones as the
/// figure has joints, and a bone past them at rest.
fn figure_matrices(bones: &[Bone], pose: &FigurePose) -> Vec<Mat4> {
  let joints = joint_transforms(pose);

  (0..bones.len())
    .map(|at| joints.get(at).copied().unwrap_or(Mat4::IDENTITY))
    .collect()
}
