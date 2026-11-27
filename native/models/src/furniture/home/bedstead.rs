//! A bedstead and its bedding: what every bed here is built from.

use crate::math::Vec3;
use crate::mesh::Surface;

use super::super::across::Across;
use super::super::bedding::{blanket, pillow, tick, tick_top};
use super::super::kit::Kit;
use super::super::palette::{cloth, dark_wood, linen, straw, wood};

/// Side of a bed post, in metres: three-inch stock.
pub(in crate::furniture) const BED_POST: f64 = 0.075;

/// Height of the underside of the side rails, in metres: room for a chest beneath.
const RAIL_FOOT: f64 = 0.22;

/// A side rail's thickness and height, in metres: a 6-by-1½ board on edge.
const RAIL: (f64, f64) = (0.038, 0.15);

/// Thickness of the head and foot boards, in metres.
const BOARD: f64 = 0.024;

/// Width of one board of the head and the foot, in metres.
const BOARD_WIDTH: f64 = 0.19;

/// Thickness of the straw tick, in metres: a sack stuffed a hand and a half deep.
const TICK: f64 = 0.16;

/// How deep the sleeper's hollow in the tick is, in metres.
const SAG: f64 = 0.035;

/// How far the tick stands in from the frame all round, in metres.
const TICK_INSET: f64 = 0.012;

/// How far the tick sits down between the rails, in metres.
const TICK_SUNK: f64 = 0.07;

/// A pillow's width, height and depth, in metres.
const PILLOW: [f64; 3] = [0.52, 0.11, 0.3];

/// The share of the bed's length the blanket covers, from the foot.
const BLANKET_SHARE: f64 = 0.7;

/// How far the blanket hangs down each side of the tick, in metres.
const BLANKET_DROP: f64 = 0.1;

/// Radius of the knob turned on top of each post, in metres.
const KNOB: f64 = 0.042;

/// The knob's outline, each (share of its radius, share of its height): a neck, a ball
/// and a button, as bed posts have been finished since they were first turned.
const KNOB_OUTLINE: [(f64, f64); 6] = [
  (0.75, 0.0),
  (0.5, 0.18),
  (1.0, 0.55),
  (0.7, 0.85),
  (0.3, 0.95),
  (0.0, 1.0),
];

/// Height of a post's knob, in metres.
const KNOB_HEIGHT: f64 = 0.09;

/// Sides of a knob up close.
const KNOB_SIDES: usize = 14;

/// Where a sleeper's middle lies above the underside of the rails, in metres: on the
/// tick. With the rails at their usual height this is 0.51 m above the floor.
pub(in crate::furniture) const LYING_OVER_RAIL_FOOT: f64 = RAIL.1 + TICK - TICK_SUNK + 0.05;

/// Height of a sleeper's middle on a bedstead that stands on the floor, in metres.
pub(in crate::furniture) const LYING_HEIGHT: f64 = RAIL_FOOT + LYING_OVER_RAIL_FOOT;

/// A bedstead with its head to the north, and how it is made up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::furniture) struct Bedstead {
  /// Its width and its length, in metres.
  pub(in crate::furniture) size: (f64, f64),
  /// How high its head end and its foot end rise above the floor it would stand on,
  /// in metres: the tops of its posts, with the boards between them.
  pub(in crate::furniture) ends: (f64, f64),
  /// How far its frame is raised above where a bed on the floor has it, in metres:
  /// the upper bed of a bunk.
  pub(in crate::furniture) lift: f64,
  /// True when it stands on four posts of its own; false when something else (a
  /// bunk's posts, a box bed's walls) carries it.
  pub(in crate::furniture) posts: bool,
  /// How many pillows lie at its head.
  pub(in crate::furniture) pillows: usize,
  /// Colour of its blanket.
  pub(in crate::furniture) blanket: [u8; 3],
}

impl Bedstead {
  /// Builds the bedstead and its bedding about the origin.
  pub(in crate::furniture) fn build(&self, kit: &mut Kit) {
    let Self {
      size,
      ends: posts,
      lift,
      posts: own_posts,
      pillows,
      blanket: blanket_color,
    } = *self;
    let (width, length) = size;
    let (half_width, half_length) = (width / 2.0, length / 2.0);
    let (post_x, post_z) = (half_width - BED_POST / 2.0, half_length - BED_POST / 2.0);
    let rail_foot = RAIL_FOOT + lift;
    let timber = dark_wood();

    for (end, height) in [(-1.0, posts.0), (1.0, posts.1)] {
      for side in [-1.0, 1.0] {
        let foot = Vec3::new(side * post_x, 0.0, end * post_z);

        if own_posts {
          kit.worn(&timber, [BED_POST, height - KNOB_HEIGHT, BED_POST], foot);
          kit.spindle(
            &timber,
            &KNOB_OUTLINE,
            (KNOB.min(BED_POST / 2.0), KNOB_HEIGHT),
            KNOB_SIDES,
            foot + Vec3::Y * (height - KNOB_HEIGHT),
          );
        }
      }

      // The boards between the two posts, from the rail up to just under their tops.
      let board = height - KNOB_HEIGHT - RAIL_FOOT - BED_POST / 2.0;

      // A bed carried inside a box has no boards of its own at its ends.
      if board > 0.0 {
        kit.planks(
          &wood(),
          [width - BED_POST * 2.0, board, BOARD],
          Vec3::new(0.0, rail_foot, end * post_z),
          Across::X,
          BOARD_WIDTH,
        );
        kit.worn(
          &timber,
          [width - BED_POST * 2.0, BOARD * 2.0, BOARD * 2.0],
          Vec3::new(0.0, rail_foot + board, end * post_z),
        );
      }
    }

    for side in [-1.0, 1.0] {
      kit.worn(
        &timber,
        [RAIL.0, RAIL.1, length - BED_POST * 2.0],
        Vec3::new(side * (half_width - RAIL.0 / 2.0), rail_foot, 0.0),
      );
    }

    let tick_width = width - RAIL.0 * 2.0 - TICK_INSET * 2.0;
    let tick_length = length - BED_POST * 2.0 - TICK_INSET * 2.0;
    let tick_foot = rail_foot + RAIL.1 - TICK_SUNK;

    // The boards the tick lies on.
    kit.block(
      &timber,
      [width - RAIL.0 * 2.0, BOARD, tick_length],
      Vec3::new(0.0, tick_foot - BOARD, 0.0),
    );
    tick(
      kit,
      &straw().on(Surface::Cloth),
      [tick_width, TICK, tick_length],
      Vec3::Y * tick_foot,
      SAG,
    );

    for at in 0..pillows {
      let x = PILLOW_PITCH * (crate::number::real(at) - crate::number::real(pillows - 1) / 2.0);

      pillow(
        kit,
        &linen(),
        PILLOW,
        Vec3::new(
          x,
          tick_foot + TICK * PILLOW_SUNK,
          -tick_length / 2.0 + PILLOW[2] * PILLOW_FROM_HEAD,
        ),
      );
    }

    let covered = tick_length * BLANKET_SHARE;
    let from = 1.0 - BLANKET_SHARE;

    blanket(
      kit,
      &cloth(blanket_color),
      (tick_width + TICK_INSET * 2.0, covered),
      Vec3::new(
        0.0,
        tick_foot + TICK - BLANKET_DROP,
        (tick_length - covered) / 2.0,
      ),
      0.0,
      |u, v| {
        BLANKET_DROP - TICK + tick_top(TICK, SAG, u, from + BLANKET_SHARE * v).max(TICK * FULL)
      },
    );
  }
}

/// How far apart two pillows lie on a wide bed, in metres: side by side.
const PILLOW_PITCH: f64 = 0.6;

/// How far up the tick's thickness a pillow's underside lies: bedded into the tick's
/// rounded head.
const PILLOW_SUNK: f64 = 0.8;

/// How far from the head of the tick a pillow's middle lies, in its own depths.
const PILLOW_FROM_HEAD: f64 = 0.75;

/// The least height the blanket is drawn at over the tick, as a share of the tick's
/// thickness: the blanket bridges the tick's rounded edge rather than following it down.
const FULL: f64 = 0.92;
