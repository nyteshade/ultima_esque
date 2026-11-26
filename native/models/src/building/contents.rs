//! The contents of a building: its stairs and its furniture.

use crate::detail::{Detail, Modelled};
use crate::math::Vec3;
use crate::model::{Collider, Marker, MarkerKind, Model};

use super::building_plan::BuildingPlan;
use super::furnishing::floor_collider;

impl BuildingPlan {
  /// Everything in the building that is not its fabric: the stairs, and every piece of
  /// furniture where the plan stands it. With it come the outlines that block a walker
  /// on the ground floor, the furniture's lights and beds, and a point just inside each
  /// outside door, where someone coming in appears.
  #[must_use]
  pub fn contents(&self, detail: Detail) -> Model {
    let mut model = Model::new();

    model.solid = self.stairs_mesh(detail);

    for placed in &self.furniture {
      let mut piece = placed.piece.model(detail);
      let floor = self.floor_level(placed.storey) + placed.lift;

      // The plan decides what blocks a walker, and only the ground floor's matter to
      // collision on the ground.
      piece.colliders.clear();
      model.add_placed(&piece, placed.turn, Vec3::new(placed.x, floor, placed.z));

      if placed.storey == 0 {
        model.colliders.extend(floor_collider(self, placed));
      }
    }

    model.colliders.extend(self.stair_colliders(0));
    model
      .markers
      .extend(self.arrivals(0).into_iter().map(|(x, z)| Marker {
        kind: MarkerKind::Entrance,
        at: Vec3::new(x, self.floor_level(0), z),
        facing: 0.0,
      }));
    model
  }

  /// Every outline that blocks a walker on one storey, as [`BuildingPlan::floor_colliders`]
  /// gives them: the same list the furnishing of the plan was checked against.
  #[must_use]
  pub fn colliders(&self, storey: usize) -> Vec<Collider> {
    self.floor_colliders(storey)
  }
}

impl Modelled for BuildingPlan {
  /// The whole building: its fabric, and up close its contents too. From far off nobody
  /// sees in at the windows, so the far levels are the fabric alone.
  fn model(&self, detail: Detail) -> Model {
    let mut model = self.fabric(detail);

    if detail.shows(FURNITURE_SEEN) {
      model.add(&self.contents(detail));
    }

    model
  }
}

/// The size of thing that must be worth drawing for a building's contents to be drawn at
/// all, in metres: a stool. That holds at the near and middle levels and not beyond.
const FURNITURE_SEEN: f64 = 0.1;
