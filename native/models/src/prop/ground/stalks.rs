//! Stands of tall stalks with a head on each: reeds and wheat.

use std::f64::consts::TAU;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::Model;
use crate::number::real;
use crate::prop::{Prop, PropSize};

use super::arc::Arc;
use super::blade::{blade, lance};
use super::dice::Dice;
use super::parts::Parts;
use super::thinning::Thinning;

/// What sets one kind of stalked grass apart from another. Lengths that are shares are
/// shares of the stand's height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct StalkLook {
  /// How many stalks stand together up close.
  pub(super) stalks: usize,
  /// Its size.
  pub(super) size: PropSize,
  /// The most a stalk leans from upright, in radians.
  pub(super) lean: f64,
  /// Width of a stalk at its foot, in metres.
  pub(super) stalk_width: f64,
  /// How many leaves each stalk carries up close.
  pub(super) leaves: usize,
  /// Length of a leaf, as a share.
  pub(super) leaf_share: f64,
  /// Width of a leaf at its root, in metres.
  pub(super) leaf_width: f64,
  /// Length of the head, as a share.
  pub(super) head_share: f64,
  /// Width of the head, in metres.
  pub(super) head_width: f64,
  /// How far the head turns over along its length, in radians: a plume hangs, an ear
  /// stands.
  pub(super) head_droop: f64,
  /// True for a head with bristles standing from it, as wheat has.
  pub(super) awned: bool,
  /// Stalk and leaf colours, used in turn, as sRGB bytes.
  pub(super) colors: &'static [[u8; 3]],
  /// Colour of the head, as sRGB bytes.
  pub(super) head: [u8; 3],
  /// How far across the stand's foot is, as a share.
  pub(super) spread_share: f64,
}

/// The shortest stalk, as a share of the tallest: a stand is never level across its top.
const SHORTEST_SHARE: f64 = 0.75;

/// How much further a stalk has turned from upright by its top, as a multiple of its
/// lean: the weight of the head bows it.
const BOW: f64 = 1.2;

/// The lowest a leaf leaves its stalk, as a share of the stalk's length.
const LOWEST_LEAF: f64 = 0.15;

/// The highest a leaf leaves its stalk, as a share of the stalk's length.
const HIGHEST_LEAF: f64 = 0.7;

/// How far from upright a leaf leaves its stalk, in radians: about 35°.
const LEAF_LEAN: f64 = 0.6;

/// How much further a leaf has turned by its tip, in radians: it arches over and hangs.
const LEAF_DROOP: f64 = 1.3;

/// How many steps the stalk is cut into where it carries leaves: one per place a leaf
/// may leave it, and enough to show its bow.
const STALK_STEPS: usize = 4;

/// How many steps a head is cut into up close: enough for a plume to droop.
const HEAD_STEPS: usize = 3;

/// Length of an awn, as a share of the head's length: wheat's bristles are about as long
/// as the ear is.
const AWN_SHARE: f64 = 0.9;

/// Width of an awn at its root, in metres: a bristle, drawn four millimetres wide so it
/// is more than a hair on screen.
const AWN_WIDTH: f64 = 0.004;

/// How many awns are drawn on each head.
const AWNS: usize = 3;

/// How far an awn leans from the line of the head, in radians.
const AWN_SPLAY: f64 = 0.35;

/// How much one stand's height differs from another's, as a share either way.
const HEIGHT_SPREAD: f64 = 0.08;

/// How much one stalk's brightness differs from another's, as a share either way.
const TONE_SPREAD: f64 = 0.08;

/// Sets a stand's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 211;

/// A stand of stalks, each with its leaves and a head.
pub(super) fn stand(look: &StalkLook, prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = look.size.reference_height * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD);
  let thinning = Thinning::of(look.stalks, detail);
  let start = dice.angle();
  let head_paint = Paint::new(look.head, Surface::Leaf);

  for (at, color) in (0..thinning.count).zip(look.colors.iter().cycle()) {
    let turn = start + TAU * (real(at) + dice.between(0.0, 1.0)) / real(thinning.count);
    let out = Vec3::Z.turned_y(turn);
    let lean = look.lean * dice.between(0.0, 1.0);
    let tall = height * dice.between(SHORTEST_SHARE, 1.0);
    let head_length = height * look.head_share;
    let stalk = Arc {
      root: out * (height * look.spread_share * dice.between(0.0, 1.0)),
      out,
      length: tall - head_length,
      lean,
      bend: lean * BOW,
    };
    let paint =
      Paint::new(*color, Surface::Leaf).toned(dice.between(1.0 - TONE_SPREAD, 1.0 + TONE_SPREAD));
    let steps = if thinning.fine {
      STALK_STEPS
    } else {
      thinning.steps
    };
    let spine = stalk.points(steps);

    parts.sheet(
      blade(&stalk, look.stalk_width * thinning.widen, 0.0, steps),
      paint,
      true,
    );

    if thinning.fine {
      for _ in 0..look.leaves {
        let from = dice.between(LOWEST_LEAF, HIGHEST_LEAF) * real(spine.len().saturating_sub(1));
        let Some(joint) = spine.get(crate::number::whole(from)) else {
          continue;
        };
        let leaf = Arc {
          root: joint.at,
          out: Vec3::Z.turned_y(dice.angle()),
          length: height * look.leaf_share * dice.between(SHORTEST_SHARE, 1.0),
          lean: LEAF_LEAN,
          bend: LEAF_DROOP,
        };

        parts.sheet(
          blade(&leaf, look.leaf_width, 0.0, thinning.steps),
          paint,
          true,
        );
      }
    }

    let Some(top) = spine.last() else {
      continue;
    };
    let nod = lean * (1.0 + BOW);
    let head = Arc {
      root: top.at,
      out,
      length: head_length,
      lean: nod,
      bend: look.head_droop,
    };
    let head_steps = if thinning.fine { HEAD_STEPS } else { 1 };
    let head_width = look.head_width * thinning.widen;

    parts.sheet(
      lance(&head, head_width, head_steps, false),
      head_paint,
      true,
    );

    if thinning.fine {
      // The same sheet again on edge gives the head body from every side.
      parts.sheet(lance(&head, head_width, head_steps, true), head_paint, true);

      if look.awned {
        for awn in 0..AWNS {
          let bristle = Arc {
            root: top.at + top.along * (head_length * dice.between(AWNS_FROM, AWNS_TO)),
            out: Vec3::Z.turned_y(turn + TAU * real(awn) / real(AWNS)),
            length: head_length * AWN_SHARE,
            lean: nod + AWN_SPLAY,
            bend: 0.0,
          };

          parts.sheet(blade(&bristle, AWN_WIDTH, 0.0, 1), head_paint, true);
        }
      }
    }
  }

  parts.grown_to(height)
}

/// The lowest an awn leaves the head, as a share of the head's length.
const AWNS_FROM: f64 = 0.3;

/// The highest an awn leaves the head, as a share of the head's length.
const AWNS_TO: f64 = 0.9;
