//! A village's tofts: each a cottage on its own ground with its croft behind.

use rules::interiors::climate::Climate;

use crate::building::{BuildingKind, BuildingStyle, Footprint};
use crate::number::real;
use crate::prop::PropSpecies;
use crate::yard::YardItem;

use super::boundary::FENCE;
use super::lot::Lot;
use super::planting::{garden_tree, tree_share};
use super::site::SiteThing;
use super::site_builder::{SiteBuilder, WAY_BETWEEN};

/// How much of the room a toft has to spare along its front a cottage may stand in
/// from the low end, as a share: cottages were set down by eye, not by a line.
const OFF_MIDDLE: f64 = 0.6;

/// The least width of the way past a cottage's end into its croft for a byre to be
/// built there, in metres: a cow led by the halter, and the 1.3 m way the yard keeps
/// up that side.
const CROFT_WAY: f64 = 1.6;

/// How much of a croft's depth behind the cottage is its yard, in metres: washing,
/// firewood and a perch of beds; what is beyond is grass with a rick, a tree or a
/// byre on it.
const YARD_DEPTH: f64 = 7.0;

/// How far beyond the yard a croft's rick and its tree stand, in metres.
const BEYOND_YARD: (f64, f64) = (2.0, 3.5);

/// Of every ten crofts, how many keep a hay rick, how many a byre and how many a pig.
const SHARES: (f64, f64, f64) = (0.6, 0.4, 0.35);

/// Where a croft's sty stands, in metres from its low fence and beyond its yard: the
/// sty's own half width (1.55 m) and half depth (2 m) and a step.
const STY_AT: (f64, f64) = (2.0, 2.4);

/// Depth of a byre with the ground before its door, in metres: a shed's 4 m, the
/// 2.5 m kept before a door and a step.
const BYRE_GROUND: f64 = 7.0;

/// A row of tofts to lay along a lot's front.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Tofts {
  /// The ground, its front on the green or the lane.
  pub(super) lot: Lot,
  /// How many tofts it is divided into.
  pub(super) count: usize,
  /// The way the village builds.
  pub(super) style: BuildingStyle,
  /// The country it stands in.
  pub(super) climate: Climate,
}

impl SiteBuilder {
  /// Builds a hay rick at (`x`, `z`) where there is room for one (it is 5.2 m across)
  /// and a haycock where there is not.
  pub(super) fn rick(&mut self, x: f64, z: f64) -> bool {
    self.yard(YardItem::HayRick, x, z, 0.0) || self.tree(PropSpecies::HaystackA, x, z)
  }

  /// One toft: the cottage at its front, the yard behind it, and beyond that the
  /// croft's grass with, as the generator has it, a hay rick, a fruit tree and a byre.
  /// An unbuilt toft is a paddock with a rick or two.
  fn toft(&mut self, lot: &Lot, built: bool, tofts: &Tofts) {
    let (x, z) = lot.at(lot.width / 2.0, lot.depth / 2.0);

    if !built {
      self.rick(x, z);

      let (x, z) = lot.at(
        lot.width / 2.0 + BEYOND_YARD.0,
        lot.depth / 2.0 + BEYOND_YARD.0,
      );

      self.tree(garden_tree(tofts.climate), x, z);

      return;
    }

    let style = self.house_style(&tofts.style, tofts.climate);
    let SiteThing::Building(plan) = self.plan(BuildingKind::Cottage, &style) else {
      return;
    };
    let Footprint::Rect { width, depth } = plan.footprint else {
      return;
    };
    // The cottage stands toward the low end of its toft, a way from the fence, and
    // what room is left over is beside its high end: the way through to the croft.
    let room = (lot.width - width - WAY_BETWEEN - CROFT_WAY).max(0.0);
    let from = WAY_BETWEEN + self.roll() * room * OFF_MIDDLE;
    let way_through = lot.width - from - width;
    let (x, z) = lot.at(from + width / 2.0, depth / 2.0);

    if !self.stand(SiteThing::Building(plan), x, z, lot.turn()) {
      return;
    }

    let yard_end = (depth + YARD_DEPTH).min(lot.depth);

    // The byre stands at the croft's far end, its door toward the cottage; the yard's
    // things are then set wherever it and the ground before its door leave room.
    if self.chance(SHARES.1) && lot.depth - depth >= BYRE_GROUND && way_through >= CROFT_WAY {
      let byre_style = if tofts.style.flat {
        tofts.style
      } else {
        BuildingStyle::BOARDED
      };
      let (_, byre_depth) = self.half_size(BuildingKind::Shed, &byre_style);

      self.building_in(
        lot,
        BuildingKind::Shed,
        &byre_style,
        lot.facing,
        WAY_BETWEEN,
        lot.depth - byre_depth * 2.0 - WAY_BETWEEN,
      );
    }

    self.backyard(
      &lot.part((FENCE, lot.width - FENCE), (depth, yard_end)),
      true,
      tofts.climate,
    );

    // What follows stands on the croft's grass beyond the yard, where there is any.
    if lot.depth - yard_end < BEYOND_YARD.1 {
      return;
    }

    if self.chance(SHARES.0) {
      let (x, z) = lot.at(lot.width - BEYOND_YARD.0, yard_end + BEYOND_YARD.0);

      self.rick(x, z);
    }

    // A sty against the croft's low fence, or a pair of hives.
    if self.chance(SHARES.2) {
      let (x, z) = lot.at(STY_AT.0, yard_end + STY_AT.1);

      self.yard(YardItem::PigSty, x, z, lot.turn());
    } else if self.chance(SHARES.2) {
      for hive in [0.0, 1.0] {
        let (x, z) = lot.at(STY_AT.0 + hive, yard_end + STY_AT.1);

        self.yard(YardItem::Beehive, x, z, lot.turn());
      }
    }

    if self.chance(tree_share(tofts.climate)) {
      let (x, z) = lot.at(lot.width / 2.0, yard_end + BEYOND_YARD.1);

      self.tree(garden_tree(tofts.climate), x, z);
    }
  }

  /// Lays a row of tofts along a lot, a fence between each two and at each end, and
  /// builds those of them that `built` says. Returns how many cottages stand.
  pub(super) fn tofts(&mut self, tofts: &Tofts, built: &[bool]) -> usize {
    let lot = tofts.lot;
    let width = lot.width / real(tofts.count.max(1));
    let before = self.site.parts.len();

    for at in 0..tofts.count {
      let from = real(at) * width;
      let toft = lot.part((from, from + width), (0.0, lot.depth));

      self.toft(&toft, built.get(at).copied().unwrap_or(false), tofts);
    }

    for at in 0..=tofts.count {
      let line = (real(at) * width).clamp(FENCE / 2.0, lot.width - FENCE / 2.0);

      self.fence_back(&lot, line, 0.0, lot.depth);
    }

    self
      .site
      .parts
      .iter()
      .skip(before)
      .filter(|part| {
        matches!(&part.thing, SiteThing::Building(plan)
          if plan.kind == BuildingKind::Cottage)
      })
      .count()
  }
}
