//! The joinery of a building: a door or a window in every opening that has one.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::Mesh;
use crate::model::{Marker, MarkerKind, Model, MovingPart};

use super::building_plan::BuildingPlan;
use super::fabric::DOOR_APPROACH;
use super::opening::Fill;

impl BuildingPlan {
  /// Every door and window of the building, each built in its own opening: frames,
  /// thresholds, steps, glass and shutters as one solid, and each door leaf as a part
  /// that swings on its jamb. With them, a point outside each outside door.
  ///
  /// Every leaf opens into the building (through an inside wall: to the north or the
  /// west): turning a leaf by its `swing` about its own `axis` through its `pivot`, by
  /// the right-hand rule, carries its free edge inward. The two leaves of a pair
  /// therefore carry opposite axes, and both open the same way.
  #[must_use]
  pub fn joinery(&self, detail: Detail) -> Model {
    let mut model = Model::new();

    for opening in &self.openings {
      let Some(frame) = self.opening_frame(opening) else {
        continue;
      };

      match &opening.fill {
        Fill::Door(size) => {
          let parts = self.door_parts(opening, size, detail);

          model.solid.append_placed(&parts.fixed, &frame);
          model.moving.extend(parts.leaves.into_iter().map(|leaf| {
            let mut mesh = Mesh::new();

            mesh.append_placed(&leaf.mesh, &frame);

            MovingPart {
              mesh,
              sheets: Mesh::new(),
              pivot: frame.point(leaf.pivot),
              axis: frame.direction(leaf.axis),
              motion: leaf.motion,
            }
          }));
        }
        Fill::Window(fill) => {
          model
            .solid
            .append_placed(&self.window_mesh(opening, fill, detail), &frame);
        }
        Fill::Open => {}
      }

      if opening.storey == 0 && opening.is_way_through() && self.is_outside(opening) {
        let (_, ahead) = self.opening_reach(opening);
        let outside = frame.point(Vec3::Z * (ahead + DOOR_APPROACH));

        model.markers.push(Marker {
          kind: MarkerKind::Entrance,
          at: Vec3::new(outside.x, 0.0, outside.z),
          facing: frame.z.x.atan2(frame.z.z),
        });
      }
    }

    model
  }
}
