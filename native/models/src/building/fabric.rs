//! The fabric of a building: everything that is built, as against what is brought in.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::{Mesh, Shading};
use crate::model::{Marker, MarkerKind, Model, MovingPart};
use crate::shape::block;

use super::building_plan::{BuildingPlan, FLOOR_RISE};
use super::footprint::Footprint;
use super::materials::WallBuild;
use super::opening::Fill;
use super::roof::RoofForm;

/// Side of a corner post of a timber frame, in metres: an 8-inch oak post.
const POST: f64 = 0.2;

/// How far a frame's timbers stand proud of the panels between them, in metres.
const POST_PROUD: f64 = 0.03;

/// How far outside a door the point lies where someone stands before going in, in
/// metres from the outside of the wall: a pace back from the step.
pub const DOOR_APPROACH: f64 = 1.0;

impl BuildingPlan {
  /// The corner posts and wall plates of a timber-framed building: dark timbers
  /// standing a little proud of the wall at each corner, along the eaves and at each
  /// upper floor.
  fn frame_timbers(&self, width: f64, depth: f64) -> Mesh {
    let mut mesh = Mesh::new();
    let timber = &self.materials.timber;
    let (half_width, half_depth) = (width / 2.0, depth / 2.0);
    let tall = self.eaves();

    for (east, south) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
      // Each post is let into the corner, showing its proud face on both walls.
      let middle = Vec3::new(
        east * (half_width + POST_PROUD - POST / 2.0),
        0.0,
        south * (half_depth + POST_PROUD - POST / 2.0),
      );

      mesh.add(
        &block(POST, tall, POST).moved(middle),
        timber,
        Shading::Flat,
      );
    }

    for storey in 1..=self.storeys.len() {
      let plate = block(width + POST_PROUD * 2.0, POST, depth + POST_PROUD * 2.0);

      mesh.add(
        &plate.moved(Vec3::Y * (self.floor_level(storey) - POST)),
        timber,
        Shading::Flat,
      );
    }

    mesh
  }

  /// Everything of the building that is built: walls, floors and inside walls with
  /// their openings, the roof, the chimney, and a door or window in every opening that
  /// has one. It is one closed surface seen from outside and from within. Doors up close
  /// are moving parts hinged on their jambs. Also where the walls block a walker (the
  /// ground floor's, with a gap at each doorway), where smoke rises, and a point outside
  /// each outside door.
  #[must_use]
  pub fn fabric(&self, detail: Detail) -> Model {
    let mut model = Model::new();

    model.solid = self.shell(detail);

    let roof = match self.roof.form {
      RoofForm::Gable {
        ridge,
        pitch_degrees,
      } => self.gable_roof(ridge, pitch_degrees, detail),
      RoofForm::Hip { pitch_degrees } | RoofForm::Cone { pitch_degrees } => {
        self.cap_roof(pitch_degrees, detail)
      }
      RoofForm::Flat => self.deck_roof(false, detail),
      RoofForm::Battlements => self.deck_roof(true, detail),
      RoofForm::Open => Mesh::new(),
    };

    model.solid.append(&roof);

    if let Some(chimney) = &self.chimney {
      model.solid.append(&self.chimney_mesh(chimney, detail));
      model.markers.push(Marker {
        kind: MarkerKind::Smoke,
        at: Vec3::new(chimney.x, chimney.top, chimney.z),
        facing: 0.0,
      });
    }

    if let Footprint::Rect { width, depth } = self.footprint
      && self.materials.build == WallBuild::Framed
      && detail.shows(POST)
    {
      model.solid.append(&self.frame_timbers(width, depth));
    }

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

    self.add_extras(&mut model, detail);

    self.add_extras(&mut model, detail);

    if detail.lod != Lod::Horizon {
      model.colliders = self.wall_colliders(0);
    } else {
      let (half_width, half_depth) = self.footprint.half_extent();

      model.colliders.push(crate::model::Collider::rect(
        0.0,
        0.0,
        half_width,
        half_depth,
        self.eaves() - FLOOR_RISE,
      ));
    }

    model
  }
}
