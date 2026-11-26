//! Bringing a grown model to its exact height.

use crate::mesh::Mesh;
use crate::model::{ColliderShape, Model};
use crate::number::narrow;

/// Scales a model evenly about the origin so that its highest point is exactly `height`
/// metres up. A tree is grown from random choices and comes out a little taller or
/// shorter than its habit says; this makes every individual the reference size, so the
/// record's scale alone decides how big it stands. A model with nothing above the
/// ground is left as it is.
pub(super) fn fit_height(model: &mut Model, height: f64) {
  let top = model.bounds().map_or(0.0, |bounds| bounds.max[1]);

  if top <= 0.0 {
    return;
  }

  let factor = height / top;
  let scale = |mesh: &mut Mesh| {
    for vertex in &mut mesh.vertices {
      vertex.position = vertex.position.map(|part| narrow(f64::from(part) * factor));
    }
  };

  scale(&mut model.solid);
  scale(&mut model.sheets);

  for collider in &mut model.colliders {
    collider.x *= factor;
    collider.z *= factor;
    collider.height *= factor;
    collider.shape = match collider.shape {
      ColliderShape::Round { radius } => ColliderShape::Round {
        radius: radius * factor,
      },
      ColliderShape::Rect {
        half_width,
        half_depth,
      } => ColliderShape::Rect {
        half_width: half_width * factor,
        half_depth: half_depth * factor,
      },
    };
  }
}
