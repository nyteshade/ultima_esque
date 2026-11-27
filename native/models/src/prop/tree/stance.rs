//! How a grown tree stands: leaned off upright, and spread wider or narrower.

use crate::math::Vec3;
use crate::mesh::Mesh;
use crate::model::{ColliderShape, Model};
use crate::number::narrow;

/// How one tree stands beside the others of its kind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Stance {
  /// How far its top is carried sideways for each metre of height, in metres: a lean
  /// of a few hundredths is a tree a degree or two off plumb.
  pub(super) lean: Vec3,
  /// How much wider (or, below 1, narrower) it spreads than it was grown.
  pub(super) widen: f64,
}

impl Stance {
  /// Stands `model` so: every point spread from the trunk's line by `widen` and then
  /// carried sideways by `lean` for each metre it stands above the ground. The foot
  /// stays where it is and the height does not change; the faces' lighting is kept, as
  /// so small a change barely turns them. Done to every level alike, it keeps the
  /// levels alike. The trunk's collider widens with the tree.
  pub(super) fn apply(&self, model: &mut Model) {
    let (lean, widen) = (self.lean, self.widen);
    let stand = |mesh: &mut Mesh| {
      for vertex in &mut mesh.vertices {
        let [x, y, z] = vertex.position.map(f64::from);

        vertex.position = [
          narrow(x * widen + lean.x * y),
          narrow(y),
          narrow(z * widen + lean.z * y),
        ];
      }
    };

    stand(&mut model.solid);
    stand(&mut model.sheets);

    for collider in &mut model.colliders {
      collider.x *= widen;
      collider.z *= widen;

      if let ColliderShape::Round { radius } = collider.shape {
        collider.shape = ColliderShape::Round {
          radius: radius * widen,
        };
      }
    }
  }
}
