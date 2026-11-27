//! A town's inn, with its yard and stable.

use crate::building::{BuildingKind, BuildingStyle};
use crate::yard::YardItem;

use super::boundary::FENCE;
use super::facing::Facing;
use super::lot::Lot;
use super::site_builder::{SiteBuilder, WAY_BETWEEN};
use super::town::{EAVESDRIP, PAVING, TownPlan};

/// Width of the cart's way in from the street to the inn's yard, in metres: a loaded
/// wain (2.5 m over its wheels) and a man leading the horse each side.
const CART_WAY: f64 = 4.5;

/// How far the horses' trough and rail stand out from the stable's front and in from
/// the yard's back fence, in metres: clear of the ground before the stable's door, a
/// horse's length.
const HORSE_GROUND: f64 = 2.6;

/// How far along the inn's front its sign hangs, in metres: clear of the ground
/// before its door, which is in the middle of a front of 14 m.
const SIGN_ALONG: f64 = 2.5;

/// Colours of the inn's sign: a dark green board with a gilt device.
const SIGN_COLOURS: ([u8; 3], [u8; 3]) = ([0x2f, 0x4a, 0x38], [0xd8, 0xb0, 0x40]);

/// How far the yard's well stands from the inn's back wall and from the yard's side,
/// in metres: clear of the ground before the back door and of the cart's turning.
const WELL_AT: (f64, f64) = (4.0, 6.0);

/// Where a cart is left in the yard, in metres from the yard's side and from the inn's
/// back wall.
const CART_AT: (f64, f64) = (9.0, 9.0);

impl SiteBuilder {
  /// The inn's ground: the inn on the street, a cart's way in beside it, a shop on the
  /// street beyond the way, and behind them the yard, with the stable across its far
  /// side facing in, a well, a cart, hay and firewood, fenced from the lane behind.
  pub(super) fn inn_ground(&mut self, lot: &Lot, plan: &TownPlan) {
    let style = plan.style;
    let Some((inn_end, inn_depth)) =
      self.building_in(lot, BuildingKind::Inn, &style, lot.facing, EAVESDRIP, 0.0)
    else {
      return;
    };
    let way = (inn_end + EAVESDRIP, inn_end + EAVESDRIP + CART_WAY);
    let shop_depth = self
      .building_in(
        lot,
        BuildingKind::Shop,
        &style,
        lot.facing,
        way.1 + EAVESDRIP,
        0.0,
      )
      .map_or(inn_depth, |(_, depth)| depth);
    let yard_from = inn_depth.max(shop_depth) + WAY_BETWEEN;

    self.pave(&lot.part(way, (-EAVESDRIP, yard_from)).patch(), PAVING.0);

    // The stable stands in the far back corner, its doors to the yard. Dry country
    // builds it as it builds everything; elsewhere it is boarded.
    let stable_style = if style.flat {
      style
    } else {
      BuildingStyle::BOARDED
    };
    let (stable_width, stable_depth) = self.half_size(BuildingKind::Stable, &stable_style);
    let stable_from = lot.width - WAY_BETWEEN - stable_depth * 2.0;
    let stable = self.building_in(
      lot,
      BuildingKind::Stable,
      &stable_style,
      lot.facing.right(),
      stable_from,
      (lot.depth - WAY_BETWEEN - stable_width * 2.0).max(yard_from),
    );
    let rear = lot.depth - FENCE;

    self.fence_back(lot, FENCE / 2.0, inn_depth, rear);
    self.fence_along(
      lot,
      lot.depth - FENCE / 2.0,
      FENCE,
      if stable.is_some() {
        stable_from
      } else {
        lot.width
      },
    );

    let (x, z) = lot.at(WELL_AT.0, inn_depth + WELL_AT.1);

    self.yard(YardItem::Well, x, z, lot.turn());

    let (x, z) = lot.at(CART_AT.0, inn_depth + CART_AT.1);
    let turn = lot.turn() + self.wander(1.0);

    self.yard(YardItem::Cart, x, z, turn);

    let (x, z) = lot.at(WELL_AT.0 / 2.0, lot.depth - WELL_AT.0 / 2.0);

    self.rick(x, z);

    let (x, z) = lot.at(WAY_BETWEEN * 1.5, inn_depth + WAY_BETWEEN);

    self.yard(YardItem::Barrels, x, z, lot.turn());

    let (x, z) = lot.at(WAY_BETWEEN, inn_depth + CART_AT.1 + WELL_AT.0);

    self.yard(YardItem::Woodpile, x, z, lot.turn() + Facing::East.turn());

    let (x, z) = lot.at(inn_end + EAVESDRIP / 2.0, -EAVESDRIP / 2.0);

    self.yard(YardItem::Lamp, x, z, 0.0);

    // Before the stable: a trough to water at, a rail to tie up at, and by the inn's
    // back door a block to mount from.
    if stable.is_some() {
      let before = stable_from - HORSE_GROUND;
      let (x, z) = lot.at(before, lot.depth - HORSE_GROUND);

      self.yard(
        YardItem::HorseTrough,
        x,
        z,
        lot.turn() + Facing::East.turn(),
      );

      let (x, z) = lot.at(before, lot.depth - HORSE_GROUND * 3.0);

      self.yard(
        YardItem::HitchingRail,
        x,
        z,
        lot.turn() + Facing::East.turn(),
      );
    }

    let (x, z) = lot.at(inn_end - HORSE_GROUND, inn_depth + HORSE_GROUND);

    self.yard(YardItem::MountingBlock, x, z, lot.turn());
    self.sign(lot, EAVESDRIP + SIGN_ALONG, 0.0, SIGN_COLOURS);
  }
}
