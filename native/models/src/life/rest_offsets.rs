//! Where each bone of a living thing stands at rest.

use super::bone::Bone;
use crate::math::Vec3;

/// Where each of `bones` has its pivot at rest, in the thing's own space: its own pivot
/// added to that of the bone it hangs from. A bone said to hang from one listed after it
/// is taken to hang from the body.
///
/// A corner of a mesh is given from its bone's pivot, so adding the bone's offset here
/// gives the corner's place in the thing's own space as it stands at rest. A renderer
/// sends corners in that space and takes the offset back out of each bone's matrix, so a
/// corner that follows two bones can be blended between them.
#[must_use]
pub fn rest_offsets(bones: &[Bone]) -> Vec<Vec3> {
  let mut rest: Vec<Vec3> = Vec::with_capacity(bones.len());

  for bone in bones {
    let from = bone
      .parent
      .and_then(|parent| rest.get(parent).copied())
      .unwrap_or(Vec3::ZERO);

    rest.push(from + bone.pivot);
  }

  rest
}

#[cfg(test)]
mod tests {
  use super::rest_offsets;
  use crate::life::Bone;
  use crate::math::Vec3;

  /// How far a place may be from where the arithmetic puts it, in metres: a millionth of a
  /// millimetre, far under anything a model is built to.
  const TOLERANCE: f64 = 1e-9;

  #[test]
  fn a_bone_stands_where_its_own_pivot_and_every_pivot_above_it_put_it() {
    // The body at the origin, a shoulder 1 m up, an elbow 0.3 m below and 0.2 m out, and
    // a bone that names one listed after it, which hangs from the body.
    let bones = [
      Bone::BODY,
      Bone::from(0, Vec3::new(0.0, 1.0, 0.0)),
      Bone::from(1, Vec3::new(0.2, -0.3, 0.0)),
      Bone::from(9, Vec3::new(0.0, 0.5, 0.0)),
    ];
    let rest = rest_offsets(&bones);

    let expected = [
      Vec3::new(0.0, 0.0, 0.0),
      Vec3::new(0.0, 1.0, 0.0),
      Vec3::new(0.2, 0.7, 0.0),
      Vec3::new(0.0, 0.5, 0.0),
    ];

    assert_eq!(rest.len(), bones.len());

    for (found, wanted) in rest.iter().zip(expected) {
      assert!(
        (found.x - wanted.x).abs() < TOLERANCE
          && (found.y - wanted.y).abs() < TOLERANCE
          && (found.z - wanted.z).abs() < TOLERANCE,
        "{found:?} is not {wanted:?}"
      );
    }
  }

  #[test]
  fn a_person_s_bones_stand_where_the_figure_s_joints_do() {
    // A person's bones are `rules::character::JOINTS`, so the offsets are the joints'
    // pivots added up: the elbow of the -x arm is 1.18 m up and 0.25 m out.
    let rest = rest_offsets(&crate::life::LifeKind::Person.bones());
    let elbow = rest[6];

    assert!((elbow.x + 0.25).abs() < TOLERANCE, "{elbow:?}");
    assert!((elbow.y - 1.18).abs() < TOLERANCE, "{elbow:?}");
    assert!(elbow.z.abs() < TOLERANCE, "{elbow:?}");
  }
}
