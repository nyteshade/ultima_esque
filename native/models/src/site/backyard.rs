//! What stands in the yard behind a house.

use std::f64::consts::FRAC_PI_2;

use rules::interiors::climate::Climate;

use crate::building::DOOR_APPROACH;
use crate::number::{real, whole};
use crate::yard::YardItem;

use super::apron::DOOR_GROUND;
use super::lot::Lot;
use super::planting::{garden_tree, tree_share};
use super::site_builder::SiteBuilder;

/// Width of the way kept up one side of a yard from its gate to the back door, in
/// metres: a walker with a bucket in each hand.
const YARD_PATH: f64 = 1.3;

/// Length of a stack of firewood and how far it stands out from the fence it is built
/// against, in metres: the woodpile's own size (2.83 by 0.96 m) and a hand's breadth.
const WOODPILE: (f64, f64) = (3.0, 0.6);

/// The least and greatest length of a washing line, in metres: two sheets' width up to
/// what one prop holds off the ground.
const WASHING: (f64, f64) = (2.5, 4.5);

/// The least width and depth of a bed of vegetables worth digging, in metres (two rows
/// 0.9 m apart), and the deepest one household keeps: a perch (5 m).
const BEDS: (f64, f64) = (2.2, 5.0);

/// How far a garden tree's trunk stands from the yard's back fence, in metres.
const TREE_FROM_FENCE: f64 = 1.6;

/// How much of a yard's depth a tree at its back takes from the beds, in metres.
const TREE_GROUND: f64 = 3.0;

/// Clear ground left between two things in a yard, in metres: room to step round.
const STEP_ROUND: f64 = 0.5;

/// Of every ten yards, how many keep a stack of firewood, hang washing, dig beds and
/// keep hens.
const SHARES: (f64, f64, f64, f64) = (0.6, 0.55, 0.75, 0.35);

/// The ground a hen coop takes with its ramp, in metres across and back: the coop's
/// own 1.8 by 2 m and a hand.
const COOP: (f64, f64) = (2.0, 2.1);

/// Width and length of one strip of a kitchen garden, in metres. Same values as the
/// beds' own (1.5 by 4.5 m: as wide as can be weeded from both sides).
const STRIP: (f64, f64) = (1.5, 4.6);

/// The most strips one yard is dug in.
const STRIPS_MOST: usize = 3;

impl SiteBuilder {
  /// Fills the yard behind a house: `yard`'s front is the house's back wall. A way is
  /// kept clear up one side (the high side `along` if `gate_high`) from the gate in the
  /// back fence to the door; the rest holds, as the settlement's generator has it, a
  /// stack of firewood against the fence with its chopping block, a washing line, a
  /// hen coop, beds of vegetables (one plot, or strips of cabbages, leeks and beans) and
  /// a tree. Everything is stood only where it is clear of the door's ground.
  pub(super) fn backyard(&mut self, yard: &Lot, gate_high: bool, climate: Climate) {
    let (from, to) = if gate_high {
      (0.0, yard.width - YARD_PATH)
    } else {
      (YARD_PATH, yard.width)
    };
    // Past the ground kept before the back door.
    let mut back = DOOR_APPROACH + DOOR_GROUND;
    let (wood, washing, beds) = (
      self.chance(SHARES.0),
      self.chance(SHARES.1),
      self.chance(SHARES.2),
    );
    let tree = self.chance(tree_share(climate));

    // Firewood is stacked along the fence away from the path, its length running back;
    // the rest of the yard's width is what the line and the beds have.
    let (mut from, mut to) = (from, to);

    if wood && yard.depth - back >= WOODPILE.0 && to - from >= WOODPILE.1 * 2.0 + WASHING.0 {
      let along = if gate_high {
        from + WOODPILE.1
      } else {
        to - WOODPILE.1
      };
      let (x, z) = yard.at(along, back + WOODPILE.0 / 2.0);

      if self.yard(YardItem::Woodpile, x, z, yard.turn() + FRAC_PI_2) {
        // Where wood is stacked it is split: the block stands at the stack's end.
        let (x, z) = yard.at(along, back + WOODPILE.0 + STEP_ROUND * 2.0);
        let turn = self.roll() * std::f64::consts::TAU;

        // A block to split on, or a horse to saw on.
        let tool = self.pick(
          &[YardItem::ChoppingBlock, YardItem::Sawhorse],
          YardItem::ChoppingBlock,
        );

        self.yard(tool, x, z, turn);

        if gate_high {
          from += WOODPILE.1 * 2.0;
        } else {
          to -= WOODPILE.1 * 2.0;
        }
      }
    }

    let (width, middle) = (to - from, f64::midpoint(from, to));
    let line = (width - STEP_ROUND).min(WASHING.1);

    if washing && line >= WASHING.0 && yard.depth - back >= STEP_ROUND * 2.0 {
      let (x, z) = yard.at(middle, back + STEP_ROUND / 2.0);

      if self.yard(YardItem::Washing { length: line }, x, z, yard.turn()) {
        back += STEP_ROUND * 2.0;
      }
    }

    let mut rear = yard.depth - STEP_ROUND / 2.0;

    if tree && rear - back >= TREE_GROUND {
      let (x, z) = yard.at(middle, yard.depth - TREE_FROM_FENCE);

      if self.tree(garden_tree(climate), x, z) {
        rear -= TREE_GROUND;
      }
    }

    // A hen coop in the back corner away from the path, its ramp toward the house.
    if self.chance(SHARES.3) && rear - back >= COOP.1 + STEP_ROUND {
      let along = if gate_high {
        from + COOP.0 / 2.0
      } else {
        to - COOP.0 / 2.0
      };
      let (x, z) = yard.at(along, rear - COOP.1 / 2.0);

      if self.yard(YardItem::HenCoop, x, z, yard.turn()) {
        rear -= COOP.1 + STEP_ROUND;
      }
    }

    // Beds dug in strips that run back from the house, a path between each two: as
    // many as the yard's width takes.
    let strips = whole((width - STEP_ROUND) / (STRIP.0 + STEP_ROUND)).min(STRIPS_MOST);

    if beds && strips >= 1 && rear - back >= STRIP.1 + STEP_ROUND && self.chance(0.5) {
      let pitch = STRIP.0 + STEP_ROUND;
      let first = middle - pitch * (real(strips) - 1.0) / 2.0;

      for strip in 0..strips {
        let crop = self.pick(
          &[YardItem::CabbageBed, YardItem::LeekBed, YardItem::BeanRows],
          YardItem::CabbageBed,
        );
        let (x, z) = yard.at(first + real(strip) * pitch, rear - STRIP.1 / 2.0);

        self.yard(crop, x, z, yard.turn() + FRAC_PI_2);
      }

      return;
    }

    let (bed_width, bed_depth) = (width - STEP_ROUND, (rear - back).min(BEDS.1));

    if beds && bed_width >= BEDS.0 && bed_depth >= BEDS.0 {
      let (x, z) = yard.at(middle, rear - bed_depth / 2.0);

      if self.yard(
        YardItem::Plot {
          width: bed_width,
          depth: bed_depth,
        },
        x,
        z,
        yard.turn(),
      ) && self.chance(SHARES.0)
      {
        // The barrow is left where the digging stopped.
        let (x, z) = yard.at(middle, rear - bed_depth - STEP_ROUND * 2.0);
        let turn = self.roll() * std::f64::consts::TAU;

        self.yard(YardItem::Wheelbarrow, x, z, turn);
      }
    }
  }
}
