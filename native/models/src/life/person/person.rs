//! A person: the bones of `rules::character` and the mesh hung on them.

use rules::character::JOINTS;

use crate::detail::Detail;
use crate::math::Vec3;

use super::super::bone::Bone;
use super::super::life_mesh::LifeMesh;
use super::carried::add_carried;
use super::head::add_head;
use super::limbs::add_limbs;
use super::trunk::add_trunk;
use super::wear::add_wear;

/// The bones of a person: the ten joints of `rules::character::JOINTS`, in their order,
/// each hung from its parent at the pivot the ported figure gives it. The ported pose
/// (`rules::character::animate`) turns them as `animate` in character.js turns the
/// browser's figure.
#[must_use]
pub(crate) fn person_bones() -> Vec<Bone> {
  JOINTS
    .iter()
    .map(|joint| {
      let [x, y, z] = joint.pivot();

      Bone {
        parent: joint.parent().map(|parent| parent.index()),
        pivot: Vec3::new(x, y, z),
      }
    })
    .collect()
}

/// A person at one level of detail, every piece included (see `LifePiece`): standing on
/// y = 0, facing +z, 1.83 m to the crown at the ordinary build. A renderer shows the
/// pieces each one has and dyes the parts in their colours.
#[must_use]
pub(crate) fn person(detail: Detail) -> LifeMesh {
  let mut mesh = LifeMesh::new();

  add_head(&mut mesh, &detail);
  add_trunk(&mut mesh, &detail);
  add_limbs(&mut mesh, &detail);
  add_wear(&mut mesh, &detail);
  add_carried(&mut mesh, &detail);

  mesh
}
