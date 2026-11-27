//! A town's church in its yard.

use std::f64::consts::FRAC_PI_2;

use crate::building::{BuildingKind, BuildingStyle};
use crate::yard::YardItem;

use super::boundary::HEDGE;
use super::lot::Lot;
use super::planting::{garden_tree, great_tree};
use super::site::SiteThing;
use super::site_builder::SiteBuilder;
use super::town::TownPlan;

/// How far the church stands back from the street, in metres: a path to its door
/// through the yard, past the cross.
const SET_BACK: f64 = 5.0;

/// Width of the church, in metres. Same value as the chapel's plan's.
const CHURCH: f64 = 12.0;

/// Width of the gap in the yard's hedge before the church door, in metres: a bier and
/// its bearers.
const LYCH_GAP: f64 = 4.0;

/// How much shorter than its stretch a length of the churchyard's wall is built, in
/// metres: a joint at each end, against the gate and the hedge.
const WALL_JOINT: f64 = 0.1;

/// How far from the path's middle the cross and the seat stand, in metres.
const BESIDE_PATH: f64 = 4.5;

/// How far in from the yard's corners its trees stand, in metres: clear of the hedge
/// and of the church's eaves.
const TREE_IN: f64 = 3.6;

impl SiteBuilder {
  /// A church in its yard: the church set back from the street behind a hedge (a fence
  /// in dry country) with a roofed lych gate in the gap before its door, hedged all round, a cross and a seat
  /// beside the path, and trees in the corners. A church is built of stone under a
  /// pitched roof wherever stone is built with at all.
  pub(super) fn churchyard(&mut self, lot: &Lot, plan: &TownPlan) {
    let hedged = !plan.style.flat;
    let style = if plan.style.flat {
      plan.style
    } else {
      BuildingStyle::CASTLE
    };
    let middle = lot.width / 2.0;
    let edge = HEDGE / 2.0;

    self.building_in(
      lot,
      BuildingKind::Chapel,
      &style,
      lot.facing,
      middle - CHURCH / 2.0,
      SET_BACK,
    );
    // The street side is a stone wall each side of the lych gate.
    for (from, to) in [
      (0.0, middle - LYCH_GAP / 2.0),
      (middle + LYCH_GAP / 2.0, lot.width),
    ] {
      let (x, z) = lot.at(f64::midpoint(from, to), edge);

      self.yard(
        YardItem::BoundaryWall {
          length: to - from - WALL_JOINT,
        },
        x,
        z,
        lot.turn(),
      );
    }

    self.hedge_along(lot, hedged, lot.depth - edge, 0.0, lot.width);
    self.hedge_back(lot, hedged, edge, HEDGE, lot.depth - HEDGE);
    self.hedge_back(lot, hedged, lot.width - edge, HEDGE, lot.depth - HEDGE);

    let (x, z) = lot.at(middle, edge);

    self.yard(YardItem::LychGate, x, z, lot.turn());

    let (x, z) = lot.at(middle - BESIDE_PATH, SET_BACK - HEDGE);

    self.yard(YardItem::Statue, x, z, lot.turn());

    let (x, z) = lot.at(middle + BESIDE_PATH, SET_BACK - HEDGE);

    self.yard(
      YardItem::Seat { backed: true },
      x,
      z,
      lot.turn() - FRAC_PI_2,
    );

    for (along, back, great) in [
      (TREE_IN, TREE_IN, true),
      (lot.width - TREE_IN, lot.depth - TREE_IN, true),
      (lot.width - TREE_IN, TREE_IN, false),
      (TREE_IN, lot.depth - TREE_IN, false),
    ] {
      let species = if great {
        great_tree(plan.climate)
      } else {
        garden_tree(plan.climate)
      };
      let (x, z) = lot.at(along, back);

      // The great trees by the street have guards against the market's beasts.
      if self.tree(species, x, z) && great && back < lot.depth / 2.0 {
        self.fixed(SiteThing::Yard(YardItem::TreeGuard), x, z, 0.0);
      }
    }
  }
}
