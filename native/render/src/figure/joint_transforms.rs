//! Where a pose puts each joint.

use glam::{Mat4, Vec3};
use rules::character::{FigurePose, JOINTS, Joint};

use crate::narrow::narrow;

/// The turn a pose gives one joint about its own pivot. Angles about x and z are applied as
/// three.js applies a `rotation` of that x and z: the turn about z first, then about x.
fn turn_of(joint: Joint, pose: &FigurePose) -> Mat4 {
  let [[hip0, knee0], [hip1, knee1]] = pose.legs;
  let [[shoulder0, out0, elbow0], [shoulder1, out1, elbow1]] = pose.arms;
  let (about_x, about_z) = match joint {
    Joint::Body => (pose.body_lean, pose.body_sway),
    Joint::Hip0 => (hip0, 0.0),
    Joint::Knee0 => (knee0, 0.0),
    Joint::Hip1 => (hip1, 0.0),
    Joint::Knee1 => (knee1, 0.0),
    Joint::Shoulder0 => (shoulder0, out0),
    Joint::Elbow0 => (elbow0, 0.0),
    Joint::Shoulder1 => (shoulder1, out1),
    Joint::Elbow1 => (elbow1, 0.0),
    Joint::Cloak => (pose.cloak, 0.0),
  };

  Mat4::from_rotation_x(narrow(about_x)) * Mat4::from_rotation_z(narrow(about_z))
}

/// For each of [`JOINTS`], in its order, the matrix that takes a point given in that joint's
/// frame to the figure's own frame: standing on y = 0, facing +z, in meters.
///
/// A joint's frame is its pivot turned by the pose, inside the frame of the joint it hangs
/// from; the body's is lifted by the pose's bob as well.
#[must_use]
pub fn joint_transforms(pose: &FigurePose) -> [Mat4; JOINTS.len()] {
  let mut transforms = [Mat4::IDENTITY; JOINTS.len()];

  for joint in JOINTS {
    let [x, y, z] = joint.pivot();
    let lift = if joint == Joint::Body {
      pose.body_lift
    } else {
      0.0
    };
    let local = Mat4::from_translation(Vec3::new(narrow(x), narrow(y + lift), narrow(z)))
      * turn_of(joint, pose);
    // `JOINTS` lists every joint after the one it hangs from, so the parent's is done.
    let parent = joint
      .parent()
      .map_or(Mat4::IDENTITY, |parent| transforms[parent.index()]);

    transforms[joint.index()] = parent * local;
  }

  transforms
}
