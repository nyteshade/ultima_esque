//! A conifer's bough drawn as one spray lying along it: what its needles come to once
//! a rung draws a single pair of branchlets for it.

use rules::color::{Rgb, lerp};

use crate::math::Vec3;
use crate::mesh::Mesh;
use crate::prop::tree::leaf::Leaf;

use super::bough::{
  BARE_SHARE, Bough, FOOT_WIND, INNER_LIGHT, NEEDLED, NORMAL_UP_AND_OUT, TIP_LIGHT,
};
use super::kind::Conifer;

/// Where a frond is widest, as a share of the needled part of its bough from where
/// the needles begin: a quarter of the way out, where the longest branchlets leave. A
/// bough's needles fill a band that is widest near the trunk and comes to a point at
/// the bough's tip.
const FROND_WIDEST: f64 = 0.25;

/// What a bough's needles carry in all, in square metres: the cards in its plane and
/// those standing off it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Carried {
  /// Area of the cards in the bough's plane.
  pub(super) flat: f64,
  /// Area of the cards standing off it.
  pub(super) stood: f64,
}

/// Adds `bough`'s needles to `mesh` as two cards from where its needles begin to
/// its tip with the area of all its branchlets' cards (`carried`), coloured from
/// `colors` (at its foot and at its end): a kite in the bough's plane, widest where
/// its longest branchlets leave and never wider than they reach there, and a kite
/// standing off it on the side its third rank of twigs stands. Neither reaches past
/// the branchlets, so a bough drawn so keeps its outline; two cards in place of a
/// pair's three, which is what lets the farthest rungs halve.
pub(super) fn add_frond(
  bough: &Bough,
  mesh: &mut Mesh,
  kind: &Conifer,
  carried: Carried,
  colors: (Rgb, Rgb),
) {
  let widest = BARE_SHARE + NEEDLED * FROND_WIDEST;
  // It reaches as far past the bough's tip as the last branchlet's twigs do.
  let (end, ending) = bough.at(kind, 1.0);
  let (foot, tip) = (
    bough.at(kind, BARE_SHARE).0,
    end + ending * (bough.reach_past_tip(kind)),
  );
  let (shoulder, forward) = bough.at(kind, widest);
  let along = (tip - foot).unit_or(bough.out);
  let length = (tip - foot).length().max(f64::MIN_POSITIVE);
  let up = (Vec3::Y - forward * forward.y).unit_or(Vec3::Y);
  let aside = forward.cross(up).unit_or(Vec3::X);
  let lit = (Vec3::Y * NORMAL_UP_AND_OUT.0 + bough.out * NORMAL_UP_AND_OUT.1).unit_or(Vec3::Y);
  // A kite covers half the box it spans.
  let reach = (carried.flat / length).min(bough.width(kind, widest) / 2.0);
  let high = 2.0 * carried.stood / length;
  let light = |share: f64| INNER_LIGHT + (1.0 - INNER_LIGHT) * share;
  let middle = BARE_SHARE + NEEDLED / 2.0;
  let tone = light(middle) * (1.0 + TIP_LIGHT) / 2.0;
  let wind =
    (tip.y / kind.height).clamp(0.0, 1.0).powi(2) * (FOOT_WIND + (1.0 - FOOT_WIND) * middle);
  let card = Leaf {
    base: foot,
    along,
    face: up,
    length,
    width: high,
    fold: 0.0,
    normal: lit,
    color: lerp(colors.0, colors.1, middle),
    wind,
  };

  card.add_corners(
    mesh,
    [
      foot,
      shoulder + aside * reach,
      tip,
      shoulder - aside * reach,
    ],
    [light(BARE_SHARE), tone, light(1.0) * TIP_LIGHT, tone],
  );
  Leaf {
    base: foot + up * (kind.rank_degrees.signum() * high / 2.0),
    face: along.cross(up),
    ..card
  }
  .add_lit(mesh, [light(BARE_SHARE), tone, light(1.0) * TIP_LIGHT]);
}
