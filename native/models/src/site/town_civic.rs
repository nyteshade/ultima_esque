//! The north side of a town: its common hall, its church and its inn.

use crate::building::{BuildingKind, BuildingStyle};
use crate::yard::YardItem;

use super::facing::Facing;
use super::lot::Lot;
use super::patch::Patch;
use super::row::Row;
use super::site_builder::{SiteBuilder, WAY_BETWEEN};
use super::town::{BACK_LANE, EAVESDRIP, PAVING, TownPlan};

/// Width of the common hall's plot, in metres: the hall's 22 m and a way round each
/// end of it.
const HALL_PLOT: f64 = 24.0;

/// Width of the churchyard along the street, in metres: the church's 12 m and 7 m of
/// yard each side, room for a hedge, a row of graves and a path round.
const CHURCHYARD: f64 = 26.0;

/// Width of the inn's ground along the street, in metres: the inn's 14 m, a cart's
/// way in beside it (4.5 m), and a shop's front (6.5 m) with ways between.
const INN_GROUND: f64 = 30.0;

/// What the leftover ground at the two ends of the north side is built with.
const END_HOUSES: [BuildingKind; 2] = [BuildingKind::TownHouse, BuildingKind::Shop];

/// How far behind the hall the town's storehouse stands, in metres: the ground kept
/// before its door and a cart's width.
const BEHIND_HALL: f64 = 3.5;

impl SiteBuilder {
  /// The common hall on its plot, its front on the street, and the town's storehouse
  /// behind it where the plot is deep enough.
  fn hall_plot(&mut self, lot: &Lot, style: &BuildingStyle) {
    let Some((_, depth)) = self.building_in(
      lot,
      BuildingKind::CommonHall,
      style,
      lot.facing,
      WAY_BETWEEN,
      0.0,
    ) else {
      return;
    };

    self.building_in(
      lot,
      BuildingKind::Storehouse,
      style,
      lot.facing,
      lot.width / 2.0 - WAY_BETWEEN * 6.0,
      depth + BEHIND_HALL,
    );

    let (x, z) = lot.at(lot.width - WAY_BETWEEN * 3.0, depth + BEHIND_HALL);

    let turn = lot.turn() + self.wander(1.0);

    self.yard(YardItem::Cart, x, z, turn);
  }

  /// Lays out the north side of a town, beyond the cross street: the common hall in
  /// the middle, facing down the main street, with a lane each side of it through to
  /// the lane inside the wall; the churchyard beyond one lane and the inn's ground
  /// beyond the other; and a house or a shop on what is left at each end.
  pub(super) fn town_civic(&mut self, plan: &TownPlan) {
    let blocks = plan.blocks;
    let band = Lot::of_patch(
      &Patch::between(
        (blocks.west + EAVESDRIP, blocks.north),
        (blocks.east - EAVESDRIP, plan.cross - EAVESDRIP),
      ),
      Facing::South,
    );
    let middle = band.width / 2.0;
    // Measured from the middle toward the church's side (-1) or the inn's (1).
    let span = |side: f64, from: f64, to: f64| {
      let (a, b) = (
        middle + side * plan.flip * from,
        middle + side * plan.flip * to,
      );

      band.part((a.min(b), a.max(b)), (0.0, band.depth))
    };
    let hall_edge = HALL_PLOT / 2.0;
    let lane_edge = hall_edge + BACK_LANE;

    self.hall_plot(&span(1.0, -hall_edge, hall_edge), &plan.style);

    for side in [-1.0, 1.0] {
      let lane = span(side, hall_edge, lane_edge).patch();

      self.pave(
        &Patch {
          south: plan.cross,
          ..lane
        },
        PAVING.0,
      );
    }

    let church = span(-1.0, lane_edge, lane_edge + CHURCHYARD);
    let inn = span(1.0, lane_edge, lane_edge + INN_GROUND);

    self.churchyard(&church, plan);
    self.inn_ground(&inn, plan);

    for (side, used) in [(-1.0, CHURCHYARD), (1.0, INN_GROUND)] {
      self.row(&Row {
        lot: span(side, lane_edge + used + WAY_BETWEEN, middle),
        kinds: &END_HOUSES,
        ends: (None, None),
        style: plan.style,
        climate: plan.climate,
      });
    }
  }
}
