//! Stands of tall jointed stalks with leaves and a head on each: reeds and wheat.

use std::f64::consts::PI;

use rules::color::{Rgb, srgb_to_linear};

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Surface};
use crate::model::Model;
use crate::number::{nearest, real};
use crate::prop::Prop;

use super::arc::{Arc, ArcPoint};
use super::blade::{blade, crossed, lance};
use super::dice::Dice;
use super::mix::mixed;
use super::parts::Parts;
use super::stalk_look::StalkLook;
use super::thinning::Thinning;

/// The shortest stalk, as a share of the tallest: a stand is never level across its top.
const SHORTEST_SHARE: f64 = 0.78;

/// How many steps a leaf and a card of the head are cut into up close: enough to arch.
const LEAF_STEPS: usize = 3;

/// The shortest leaf, as a share of the longest.
const SHORTEST_LEAF: f64 = 0.6;

/// How far a leaf's bearing strays from its rank, in radians either way: leaves stand in
/// two ranks on opposite sides of a grass stalk, never quite in line.
const RANK_STRAY: f64 = 0.5;

/// How much brighter or darker one joint of a stalk is than the next, as a share: the
/// change of tone at each node is what makes a cane read as jointed.
const JOINT_TONE: f64 = 0.1;

/// Width of a bristle at its root, in metres: a wheat awn is under a millimetre, drawn
/// three so that it is more than a hair on screen.
const AWN_WIDTH: f64 = 0.003;

/// Which bristles of a head are drawn beyond the near level: every third.
const AWN_EVERY: usize = 3;

/// How far a bristle leans away from the line of the head, as a share: about 20°.
const AWN_SPLAY: f64 = 0.35;

/// The span of the head, as shares of its length, that bristles leave it from.
const AWN_SPAN: (f64, f64) = (0.15, 0.9);

/// Where a stalk's stem is cut when it is drawn in two pieces, as a share of its joints.
const HALFWAY: f64 = 0.5;

/// How much one stand's height differs from another's, as a share either way.
const HEIGHT_SPREAD: f64 = 0.08;

/// How much one stalk's brightness differs from another's, as a share either way.
const TONE_SPREAD: f64 = 0.08;

/// Sets a stand's draws apart from every other prop's. Any fixed number serves.
const SALT: i32 = 211;

/// A stand of stalks: each a jointed stem, bowed by its head, with leaves in two ranks
/// and a plume or an ear at its top.
pub(super) fn stand(look: &StalkLook, prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let height = look.size.reference_height * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD);
  let scale = height / look.size.reference_height;
  let thinning = Thinning::of(detail, LEAF_STEPS, true);
  let stalks = thinning.grown(look.stalks);
  let grow = |parts: &mut Parts, dice: &mut Dice, at: usize, widen: f64| {
    let out = Vec3::Z.turned_y(dice.angle());
    let lean = look.lean * dice.unit();
    let tall = dice.between(SHORTEST_SHARE, 1.0);
    let head_length = look.head_length * scale;
    let stalk = Arc {
      root: Vec3::Z.turned_y(dice.angle()) * (look.foot * scale * dice.unit().sqrt()),
      out,
      // The first stalk is the tallest, so every stand reaches its height.
      length: height * if at == 0 { 1.0 } else { tall } - head_length,
      lean,
      bend: lean * look.bow,
    };
    let tone = dice.between(1.0 - TONE_SPREAD, 1.0 + TONE_SPREAD);
    let rank = dice.angle();
    // The same joints at every level, so leaves and head leave the stalk at one place.
    let spine = stalk.points(look.internodes);
    let mut grower = Stalk {
      look,
      parts,
      dice,
      thinning,
      scale,
      widen,
      tone,
      pieces: thinning.steps(&stalk),
    };

    grower.stem(&spine);
    grower.leaves(&spine, rank);
    grower.head(&spine, out, lean * (1.0 + look.bow));
  };
  // Every stalk is grown once to find how far it reaches, and those the level keeps are
  // then grown again from the same draws, at the width they are drawn at.
  let mut draws = Vec::with_capacity(stalks);
  let mut reaches = Vec::with_capacity(stalks);

  for at in 0..stalks {
    let mut alone = Parts::new();

    draws.push(dice.clone());
    grow(&mut alone, &mut dice, at, 1.0);
    reaches.push(alone.reach());
  }

  for (at, (widen, mut draw)) in thinning.chosen(&reaches).into_iter().zip(draws).enumerate() {
    if let Some(widen) = widen {
      grow(&mut parts, &mut draw, at, widen);
    }
  }

  parts.grown_to(height)
}

/// One stalk being grown: what its pieces share.
struct Stalk<'a> {
  /// The kind of grass.
  look: &'a StalkLook,
  /// Where its pieces go.
  parts: &'a mut Parts,
  /// The stand's draws.
  dice: &'a mut Dice,
  /// How the stand is thinned at this level.
  thinning: Thinning,
  /// How much larger this stand is than the reference.
  scale: f64,
  /// How many times wider each piece is drawn, for the stalks left out.
  widen: f64,
  /// How bright this stalk is against its kind's colours.
  tone: f64,
  /// How many pieces the stem is drawn in beyond the near level.
  pieces: usize,
}

impl Stalk<'_> {
  /// Adds a sheet in `color`.
  fn sheet(&mut self, shape: crate::shape::Shape, color: Rgb) {
    self.parts.sheet(
      shape,
      Paint::linear(color, Surface::Leaf).toned(self.tone),
      true,
    );
  }

  /// The stem: up close one crossed pair of ribbons per joint, each a step of tone from
  /// the last and turning from the foot's colour to the top's; farther off two pieces,
  /// then one.
  fn stem(&mut self, spine: &[ArcPoint]) {
    let joints = spine.len().saturating_sub(1);
    let pieces = if self.thinning.fine {
      joints
    } else {
      self.pieces
    };
    let width = self.look.stalk_width * self.scale * self.widen;

    for piece in 0..pieces {
      let from = nearest(real(joints * piece) / real(pieces));
      let to = nearest(real(joints * (piece + 1)) / real(pieces));
      let (Some(&low), Some(&high)) = (spine.get(from), spine.get(to)) else {
        continue;
      };
      let share = (real(piece) + HALFWAY) / real(pieces);
      let step = if piece.is_multiple_of(2) {
        1.0 + JOINT_TONE
      } else {
        1.0 - JOINT_TONE
      };
      let color = mixed(self.look.foot_color, self.look.top_color, share);

      // A cane's grain runs along it.
      self.parts.sheet(
        crossed(&[low, high], width),
        Paint::linear(
          rules::color::scale(color, if self.thinning.fine { step } else { 1.0 }),
          Surface::Leaf,
        )
        .toned(self.tone)
        .along(high.at - low.at),
        true,
      );
    }
  }

  /// The leaves: in two ranks on opposite sides of the stalk, each leaving a joint,
  /// standing off and arching over.
  fn leaves(&mut self, spine: &[ArcPoint], rank: f64) {
    let joints = spine.len().saturating_sub(1);
    let (lowest, highest) = self.look.leaf_span;

    for leaf in 0..self.look.leaves {
      let share = lowest + (highest - lowest) * real(leaf) / real(self.look.leaves.max(2) - 1);
      let stray = self.dice.between(-RANK_STRAY, RANK_STRAY);
      let length = self.look.leaf_length * self.scale * self.dice.between(SHORTEST_LEAF, 1.0);
      let Some(joint) = spine.get(nearest(share * real(joints))) else {
        continue;
      };
      let arc = Arc {
        root: joint.at,
        out: Vec3::Z.turned_y(rank + PI * real(leaf) + stray),
        length,
        lean: self.look.leaf_lean,
        bend: self.look.leaf_droop,
      };

      self.sheet(
        blade(
          &self.thinning.stations(&arc),
          self.look.leaf_width * self.scale * self.widen,
          0.0,
        ),
        srgb_to_linear(self.look.leaf_color),
      );
    }
  }

  /// The head: cards along a line that carries on from the stalk and turns over, fanned
  /// apart for a plume, with the bristles of a bearded ear standing from it.
  fn head(&mut self, spine: &[ArcPoint], out: Vec3, nod: f64) {
    let Some(top) = spine.last().copied() else {
      return;
    };
    let length = self.look.head_length * self.scale;
    let color = srgb_to_linear(self.look.head_color);
    let line = Arc {
      root: top.at,
      out,
      length,
      lean: nod,
      bend: self.look.head_droop,
    };

    for card in 0..self.look.head_cards {
      let fan = self.look.head_fan;
      let arc = Arc {
        out: out.turned_y(self.dice.between(-fan, fan)),
        lean: nod + self.dice.between(-fan, fan),
        ..line
      };

      self.sheet(
        lance(
          &self.thinning.stations(&arc),
          self.look.head_width * self.scale * self.widen,
          card % 2 == 1,
        ),
        color,
      );
    }

    let along = line.points(self.look.awns.max(1));

    // Beyond the near level every third bristle is drawn, three times as wide.
    let every = if self.thinning.fine { 1 } else { AWN_EVERY };

    for awn in 0..self.look.awns {
      let share = self.dice.between(AWN_SPAN.0, AWN_SPAN.1);
      let aside = self.dice.direction();
      let Some(from) = along.get(nearest(share * real(self.look.awns))) else {
        continue;
      };
      let bristle = Arc::toward(
        from.at,
        (from.along + aside * AWN_SPLAY).unit_or(from.along),
        self.look.awn_length * self.scale,
      );

      if awn.is_multiple_of(every) {
        self.sheet(
          blade(
            &bristle.points(1),
            AWN_WIDTH * self.scale * self.widen * real(every),
            0.0,
          ),
          color,
        );
      }
    }
  }
}
