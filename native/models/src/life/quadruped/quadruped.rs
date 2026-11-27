//! A four-footed animal of one species: its bones and its mesh.

use crate::detail::Detail;

use super::super::bone::Bone;
use super::super::life_mesh::LifeMesh;
use super::super::species::Species;
use super::body::add_body;
use super::bones::quadruped_bones;
use super::build::Build;
use super::head::add_head;
use super::legs::add_legs;

/// The bones of an animal of `species`: the body; the neck, which the herd rule lowers to
/// graze; the upper and lower part of each leg, in the herd rule's order of the legs; and
/// the tail.
#[must_use]
pub(crate) fn quadruped_bones_of(species: Species) -> Vec<Bone> {
  quadruped_bones(&Build::of(species))
}

/// An animal of `species` at one level of detail, at its own true size: standing on
/// y = 0 and facing +z. The coat takes the skin dye and the belly the hair dye; a mule's
/// pack is its own piece.
#[must_use]
pub(crate) fn quadruped(species: Species, detail: Detail) -> LifeMesh {
  let build = Build::of(species);
  let mut mesh = LifeMesh::new();

  add_body(&mut mesh, &detail, &build);
  add_legs(&mut mesh, &detail, &build);
  add_head(&mut mesh, &detail, &build);

  mesh
}

/// How far the body of an animal of `species` comes down when it lies, in metres: its
/// belly to a hand's breadth off the ground.
#[must_use]
pub fn lying_drop(species: Species) -> f64 {
  let build = Build::of(species);

  (build.body_height() - build.half_depth - BELLY_OFF_THE_GROUND).max(0.0)
}

/// How far off the ground a lying animal's belly stays, in metres: its folded legs under
/// it.
const BELLY_OFF_THE_GROUND: f64 = 0.12;
