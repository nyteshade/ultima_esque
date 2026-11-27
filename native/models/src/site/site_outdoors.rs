//! A settlement out of doors, as a walker meets it: what is solid and where the doors
//! are, worked out from the layout without building a mesh of any house.

use crate::building::{BuildingPlan, DOOR_APPROACH};
use crate::detail::{Detail, Lod, Modelled};
use crate::math::Vec3;
use crate::model::Collider;

use super::site::{Site, SitePart, SiteThing};

impl Site {
  /// Everything in the settlement that stops a walker out of doors, each outline where
  /// it stands: the ground-floor walls of every building with a gap at each doorway,
  /// every yard thing, tree and monument, and the wall round the place. The same
  /// outlines the whole model carries (see [`Modelled::model`]), less the furniture
  /// indoors.
  #[must_use]
  pub fn outdoor_colliders(&self) -> Vec<Collider> {
    // A coarse level of a small thing is cheap to build and is solid over the same
    // ground as the finest; the coarsest of all may be solid as one box.
    let coarse = Detail::stock(Lod::Far);

    self
      .parts
      .iter()
      .flat_map(|part| {
        let colliders = match &part.thing {
          SiteThing::Building(plan) => plan.wall_colliders(0),
          SiteThing::Yard(item) => item.model(coarse).colliders,
          SiteThing::Prop(prop) => prop.model(coarse).colliders,
          SiteThing::Monument(monument) => monument.model(coarse).colliders,
          SiteThing::Wall(wall) => wall.colliders(),
        };
        let by = Vec3::new(part.x, 0.0, part.z);

        colliders
          .into_iter()
          .map(move |collider| collider.placed(part.turn, by))
      })
      .collect()
  }

  /// The point outside each outside door of one building where someone stands before
  /// going in, front door first.
  pub(super) fn doorsteps_at<'plan>(
    plan: &'plan BuildingPlan,
    part: &'plan SitePart,
  ) -> impl Iterator<Item = (f64, f64)> + 'plan {
    plan.entrances().filter_map(move |opening| {
      let frame = plan.opening_frame(opening)?;
      let (_, ahead) = plan.opening_reach(opening);
      let outside = frame.point(Vec3::Z * (ahead + DOOR_APPROACH));
      let placed = Vec3::new(outside.x, 0.0, outside.z).turned_y(part.turn);

      Some((part.x + placed.x, part.z + placed.z))
    })
  }

  /// The point outside each outside door of each building where someone stands before
  /// going in, as (x, z) in metres east and south of the settlement's middle: the same
  /// points the whole model carries as its entrance markers.
  #[must_use]
  pub fn doorsteps(&self) -> Vec<(f64, f64)> {
    self
      .buildings()
      .flat_map(|(plan, part)| Self::doorsteps_at(plan, part))
      .collect()
  }
}
