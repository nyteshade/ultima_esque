//! A living thing at every step of detail, with the bones it is posed by.

use crate::detail::{Detail, HALF_STEP, Lod};
use crate::math::Vec3;

use super::bone::Bone;
use super::life_mesh::LifeMesh;
use super::life_rung::LifeRung;

/// A living thing: its bones and its mesh at seven steps of detail, each twice as coarse
/// as the one before and meant for twice the distance (from 0, 15, 30, 60, 120, 240 and
/// 480 m), the steps of a `LodLadder`. Every rung hangs its corners on the same bones.
#[derive(Debug, Clone, PartialEq)]
pub struct LifeModel {
  /// The hinges, each after the one it hangs from; the first is the body.
  pub bones: Vec<Bone>,
  /// The meshes, nearest first.
  pub rungs: Vec<LifeRung>,
}

impl LifeModel {
  /// Builds the thing by asking `build` for each rung in turn at `quality`. `build` gives
  /// the mesh in the thing's own space at rest, as `LifeMesh` is built; each is then hung
  /// from its bones.
  #[must_use]
  pub fn build(quality: f64, bones: Vec<Bone>, build: impl Fn(Detail) -> LifeMesh) -> Self {
    let rest = rest_of(&bones);
    let mut rungs = Vec::with_capacity(Lod::ALL.len() * 2 - 1);

    for lod in Lod::ALL {
      let steps: &[f64] = if lod == Lod::Horizon {
        &[1.0]
      } else {
        &[1.0, HALF_STEP]
      };

      for &coarser in steps {
        let detail = Detail::between(lod, quality, coarser);

        rungs.push(LifeRung {
          from_metres: detail.from_metres(),
          mesh: build(detail).hung_from(&rest),
        });
      }
    }

    Self { bones, rungs }
  }

  /// Where each bone's pivot is in the thing's own space at rest, in the bones' order.
  #[must_use]
  pub fn rest(&self) -> Vec<Vec3> {
    rest_of(&self.bones)
  }

  /// How many triangles each rung has, nearest first.
  #[must_use]
  pub fn triangle_counts(&self) -> Vec<usize> {
    self
      .rungs
      .iter()
      .map(|rung| rung.mesh.triangle_count())
      .collect()
  }

  /// The furthest any corner of any rung is from its own bone's pivot, in metres.
  #[must_use]
  pub fn reach(&self) -> f64 {
    self
      .rungs
      .iter()
      .map(|rung| rung.mesh.reach())
      .fold(0.0, f64::max)
  }
}

/// Where each of `bones` has its pivot at rest, in the thing's own space: its own pivot
/// added to that of the bone it hangs from. A bone said to hang from one listed after it
/// is taken to hang from the body.
fn rest_of(bones: &[Bone]) -> Vec<Vec3> {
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
