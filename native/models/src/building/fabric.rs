//! The fabric of a building: everything that is built, as against what is brought in.

use crate::detail::{Detail, Lod};
use crate::math::Vec3;
use crate::mesh::Mesh;
use crate::model::{Marker, MarkerKind, Model};

use super::building_plan::{BuildingPlan, FLOOR_RISE};
use super::roof::RoofForm;

/// How far outside a door the point lies where someone stands before going in, in
/// metres from the outside of the wall: a pace back from the step.
pub const DOOR_APPROACH: f64 = 1.0;

impl BuildingPlan {
  /// Everything of the building that is built: walls, floors and inside walls with
  /// their openings, the roof, the chimney, and a door or window in every opening that
  /// has one. It is one closed surface seen from outside and from within. Doors up close
  /// are moving parts hinged on their jambs. Also everything of it that is solid to a
  /// walker on every storey ([`BuildingPlan::solids`]), where smoke rises, and a point outside
  /// each outside door.
  #[must_use]
  pub fn fabric(&self, detail: Detail) -> Model {
    let mut model = Model::new();

    model.solid = self.shell(detail);

    let roof = match self.roof.form {
      RoofForm::Gable { .. } => self.gable_roof(detail),
      RoofForm::Hip { pitch_degrees } | RoofForm::Cone { pitch_degrees } => {
        self.spire_roof(pitch_degrees, detail)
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

    if detail.lod != Lod::Horizon {
      let panels = self.wall_panels();

      model.solid.append(&self.plinth(&panels, detail));
      model.solid.append(&self.masonry(&panels, detail));
      model.solid.append(&self.wall_dressings(&panels, detail));
      model.solid.append(&self.timber_frame(&panels, detail));
      model.solid.append(&self.coping(&panels, detail));
      model.solid.append(&self.floor_pieces(detail));
      model.solid.append(&self.floor_joists(detail));

      for (at, panel) in panels.iter().enumerate() {
        model
          .solid
          .append(&self.opening_dressings(panel, at, detail));
      }
    }

    model.add(&self.joinery(detail));
    self.add_extras(&mut model, detail);

    self.add_extras(&mut model, detail);

    if detail.lod != Lod::Horizon {
      model.colliders = self.solids();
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
