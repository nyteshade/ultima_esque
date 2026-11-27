//! A town's market place and what stands in its streets.

use crate::number::{real, whole};
use crate::yard::YardItem;

use super::site_builder::SiteBuilder;
use super::town::{CROSS_STREET, MAIN_STREET, TownPlan, WALL_LANE};

/// Colours of the stalls' awnings. Same values as `AWNINGS` in
/// `renderer/interiors/rooms/town.js`.
const AWNINGS: [[u8; 3]; 5] = [
  [0xb5, 0x48, 0x3a],
  [0x3f, 0x6f, 0x8a],
  [0xc9, 0xa2, 0x4a],
  [0x5a, 0x8a, 0x4a],
  [0x7a, 0x4a, 0x7a],
];

/// How far in from the market's edge the middle of each of its two files of stalls
/// stands, in metres: a stall is 4.4 m long, which leaves 1.5 m between its end and
/// the ground kept before the shop doors. In a square 28 m across that leaves a way
/// 12 m wide up the middle for the cross, the fountain and the carts.
const STALL_FROM_EDGE: f64 = 5.5;

/// The most carts and hand carts left standing in a market.
const CARTS_MOST: usize = 3;

/// How far apart the stalls of a file stand, front to front, in metres: a stall's own
/// depth (2.1 m) and an aisle two can pass in.
const STALL_PITCH: f64 = 4.5;

/// How far the first stall stands from the cross street and the last from the head of
/// the main street, in metres.
const STALL_MARGIN: f64 = 3.0;

/// The fewest stalls a market has on a day, and how many more it may have.
const STALLS: (usize, f64) = (3, 4.0);

/// How far apart the market cross and the town's water stand, in metres: the cross's
/// steps (3.5 m across), the fountain's basin (5.6 m) and a cart's way between.
const CROSS_APART: f64 = 9.0;

/// How far from a stall's middle its goods stand, in metres: half the stall's 4.4 m
/// and half a stack of barrels.
const GOODS_BESIDE: f64 = 3.3;

/// The longest length the main street's kennel is laid in, in metres: short enough to
/// follow the fall of real ground, as the wall's stretches are.
const KENNEL: f64 = 6.0;

/// The share of towns whose market has a fountain; the others have a cistern.
const FOUNTAINS: f64 = 0.6;

/// How far from the market's middle line the trough, the notice board and the stocks
/// stand, in metres: clear of the fountain's 2.8 m basin and of a cart passing it.
const BESIDE_FOUNTAIN: f64 = 5.0;

/// How far in from a corner of the market a lamp stands, in metres.
const LAMP_IN: f64 = 0.4;

impl SiteBuilder {
  /// Fills a town's market place: the market cross and a fountain or a cistern on the
  /// main street's line; stalls in two files either side, each with its goods; carts
  /// among them; a horse trough, the notice board and the stocks; a lamp at each
  /// corner. Then what stands about the rest of the town's streets: a well and a pump
  /// in the lane inside the wall at the ends of the cross street, the kennel down the
  /// main street, and a cart and cressets inside the gate.
  pub(super) fn town_market(&mut self, plan: &TownPlan) {
    let market = plan.market();
    let body_north = plan.cross + CROSS_STREET;
    let (middle_x, _) = market.middle();
    let body_middle = f64::midpoint(body_north, market.south);
    // The market cross stands where the main street's line meets the market's middle;
    // the town's water (a fountain, or the cistern its conduit fills) is between the
    // cross and the common hall.
    let water = if self.chance(FOUNTAINS) {
      YardItem::Fountain
    } else {
      YardItem::Cistern
    };

    self.yard(
      YardItem::MarketCross,
      middle_x,
      body_middle + CROSS_APART / 2.0,
      0.0,
    );
    self.yard(water, middle_x, body_middle - CROSS_APART / 2.0, 0.0);

    let rows = whole((market.south - body_north - STALL_MARGIN * 2.0) / STALL_PITCH) + 1;
    let file = market.width() / 2.0 - STALL_FROM_EDGE;
    let places: Vec<(f64, f64)> = (0..rows)
      .flat_map(|row| {
        let z = body_north + STALL_MARGIN + real(row) * STALL_PITCH;

        [(-file, z), (file, z)]
      })
      .collect();
    let stalls = STALLS.0 + whole(self.roll() * STALLS.1);
    let first = whole(self.roll() * real(places.len()));
    // A stall's goods stand at its end toward the middle of a square, and toward the
    // houses in a market street, whose middle is the carts' way.
    let goods_side = if file > GOODS_BESIDE + STALL_PITCH {
      -1.0
    } else {
      1.0
    };
    let (mut stood, mut carts) = (0, 0);

    for at in 0..places.len() {
      let Some(&(x, z)) = places.get((first + at) % places.len()) else {
        continue;
      };
      let turn = self.roll() * std::f64::consts::TAU;

      if stood < stalls {
        let awning = self.pick(&AWNINGS, AWNINGS[0]);
        let facing = if self.chance(0.5) {
          0.0
        } else {
          std::f64::consts::PI
        };

        if self.yard(YardItem::Stall { awning }, x, z, facing) {
          let goods = self.pick(
            &[YardItem::Barrels, YardItem::Crates, YardItem::Sacks],
            YardItem::Crates,
          );

          self.yard(goods, x + goods_side * x.signum() * GOODS_BESIDE, z, facing);
          stood += 1;
        }
      } else if carts == 0 {
        carts += usize::from(self.yard(YardItem::Cart, x, z, turn));
      } else if carts < CARTS_MOST {
        carts += usize::from(self.yard(YardItem::HandCart, x, z, turn));
      }
    }

    for (east, south) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
      let (half_x, half_z) = (
        market.width() / 2.0 - LAMP_IN,
        market.depth() / 2.0 - LAMP_IN,
      );
      let (_, middle_z) = market.middle();

      self.yard(
        YardItem::Lamp,
        east * half_x,
        middle_z + south * half_z,
        0.0,
      );
    }

    // Beside the fountain: a trough for the beasts on market day. At the market's head,
    // before the common hall: the notice board one side of the main street's line and
    // the stocks the other.
    self.yard(
      YardItem::HorseTrough,
      middle_x + BESIDE_FOUNTAIN,
      body_middle - CROSS_APART / 2.0,
      std::f64::consts::FRAC_PI_2,
    );
    self.yard(
      YardItem::NoticeBoard,
      -plan.flip * BESIDE_FOUNTAIN,
      plan.cross + LAMP_IN * 2.0,
      0.0,
    );
    self.yard(
      YardItem::Stocks,
      plan.flip * BESIDE_FOUNTAIN,
      body_north + LAMP_IN * 2.0,
      0.0,
    );

    let blocks = plan.blocks;

    for side in [-1.0, 1.0] {
      // A well at one end of the cross street and a pump at the other, in the lane
      // inside the wall; a cresset each side of the street inside the gate.
      let water = if side * plan.flip > 0.0 {
        YardItem::Well
      } else {
        YardItem::Pump
      };

      self.yard(
        water,
        side * (blocks.east + WALL_LANE / 2.0),
        plan.cross + CROSS_STREET / 2.0,
        0.0,
      );
      self.yard(
        YardItem::Cresset,
        side * (MAIN_STREET / 2.0 + LAMP_IN),
        blocks.south + LAMP_IN,
        0.0,
      );
    }

    // The kennel: the drain down the middle of the main street, laid in lengths.
    let lengths = whole((blocks.south - market.south) / KENNEL).max(1);
    let length = (blocks.south - market.south) / real(lengths);

    for at in 0..lengths {
      self.yard(
        YardItem::Kennel { length },
        middle_x,
        market.south + (real(at) + 0.5) * length,
        std::f64::consts::FRAC_PI_2,
      );
    }

    let turn = self.roll() * std::f64::consts::TAU;

    self.yard(
      YardItem::Cart,
      plan.flip * (MAIN_STREET + WALL_LANE),
      blocks.south + WALL_LANE / 2.0,
      turn,
    );
  }
}
