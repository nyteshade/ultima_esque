//! A range of buildings against a wall.

use crate::building::{BuildingKind, BuildingStyle, DOOR_APPROACH, Footprint, WallRef, WallSide};

use super::apron::DOOR_GROUND;
use super::lot::Lot;
use super::site::{Site, SiteThing};
use super::site_builder::SiteBuilder;

impl SiteBuilder {
  /// Stands buildings side by side along a lot, each facing the lot's way with its
  /// back wall on the lot's back edge, as a castle's lodgings stand against its
  /// curtain; one with a door in its back wall stands forward of the edge by the
  /// ground kept before a door. The first begins `from` metres along and each next
  /// one `gap` metres beyond the last. Returns where the last one ends along the lot.
  pub(super) fn range(
    &mut self,
    lot: &Lot,
    kinds: &[(BuildingKind, BuildingStyle)],
    from: f64,
    gap: f64,
  ) -> f64 {
    let mut along = from;

    for (kind, style) in kinds {
      let SiteThing::Building(plan) = self.plan(*kind, style) else {
        continue;
      };
      let Footprint::Rect { width, depth } = plan.footprint else {
        continue;
      };
      let back_door = plan
        .entrances()
        .any(|door| door.wall == WallRef::Outer(WallSide::North));
      let behind = if back_door {
        DOOR_APPROACH + DOOR_GROUND
      } else {
        0.0
      };
      let (x, z) = lot.at(along + width / 2.0, lot.depth - behind - depth / 2.0);

      // A building there is no room for leaves its place empty: the rest of the
      // range stands where it was meant to.
      self.stand(SiteThing::Building(plan), x, z, lot.turn());
      along += width + gap;
    }

    along - gap
  }

  /// The length a range of `kinds` takes along its lot with no gaps between: the sum
  /// of their widths.
  pub(super) fn range_length(&mut self, kinds: &[(BuildingKind, BuildingStyle)]) -> f64 {
    kinds
      .iter()
      .map(|(kind, style)| self.half_size(*kind, style).0 * 2.0)
      .sum()
  }

  /// Where someone stands before the front door of the first building of `kind`
  /// standing so far, as (x, z).
  pub(super) fn doorstep_of(&self, kind: BuildingKind) -> Option<(f64, f64)> {
    self
      .site
      .buildings()
      .find(|(plan, _)| plan.kind == kind)
      .and_then(|(plan, part)| Site::doorsteps_at(plan, part).next())
  }
}
