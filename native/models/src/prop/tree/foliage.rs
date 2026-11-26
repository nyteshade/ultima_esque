//! The leaves of a broadleaf tree, laid along its twigs.

use rules::color::{Rgb, scale};
use world::rng::Mulberry32;

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::Mesh;
use crate::number::{nearest, real};

use super::chance::{between, spoke};
use super::leaf::Leaf;
use super::limb::Limb;

/// How the leaves of one kind of tree look.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct LeafLook {
  /// How many leaf sheets the tree carries up close.
  pub(super) count: usize,
  /// Length of one sheet up close, in metres. A sheet stands for a spray of leaves on
  /// one shoot, not a single leaf: a real crown has a hundred thousand.
  pub(super) length: f64,
  /// Width of a sheet as a share of its length.
  pub(super) slender: f64,
  /// How far sheets hang below level, as a share of a metre of "down" per metre.
  pub(super) droop: f64,
  /// Colour of a leaf in full light, linear.
  pub(super) color: Rgb,
}

/// How bright the lowest leaves of a crown are beside the highest. Same value as the
/// `0.62` in `leafCrown` in `renderer/models/foliage.js`.
const LOWEST_LIGHT: f64 = 0.62;

/// How much one leaf's brightness differs from the next, either way. Same value as the
/// `0.9 + 0.2 * rng()` in `leafCrown`.
const LEAF_VARIETY: f64 = 0.1;

/// How bright a leaf at the very middle of the crown is beside one at its edge: the
/// crown shades its own inside.
const INNER_LIGHT: f64 = 0.7;

/// How far a leaf's lighting normal leans from its own face toward "out of the crown",
/// 0–1. The browser version lights every card straight out from the crown; a half keeps
/// some of each leaf's own tilt, so the crown glitters as well as rounds.
const NORMAL_OUTWARD: f64 = 0.6;

/// How much a leaf's lighting normal leans upward. Same value as the `lerp(up, 0.25)`
/// in `leafCrown`.
const NORMAL_UPWARD: f64 = 0.25;

/// How far a leaf sheet is folded along its midrib, as a share of its width.
const LEAF_FOLD: f64 = 0.22;

/// The share of a twig's length, from its foot, that is bare of leaves.
const BARE_FOOT: f64 = 0.15;

/// How much the size of a leaf differs from the next, either way.
const SIZE_VARIETY: f64 = 0.25;

/// How much a leaf leans along its twig and out of the crown, beside standing straight
/// out from the twig, as a share of a metre per metre: leaves reach forward and out to
/// the light.
const FORWARD_LEAN: f64 = 0.5;

/// What the leaves are laid over: the twigs, and the crown they make up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Crown<'a> {
  /// The limbs that bear leaves.
  pub(super) twigs: &'a [&'a Limb],
  /// The middle of the crown.
  pub(super) center: Vec3,
  /// Height of the lowest leaves, in metres.
  pub(super) foot: f64,
  /// Height of the tree, in metres.
  pub(super) top: f64,
  /// How far the crown reaches from its middle, in metres.
  pub(super) radius: f64,
}

/// How far from its twig a leaf may start, in metres up close: leaves stand on side
/// shoots too short to draw, a hand or two from the twig.
const SHOOT_REACH: f64 = 0.3;

/// How many sheets a tree carries at a level and how many times longer each is than up
/// close. A sheet twice as long covers four times the area, so each level, seen from
/// four times as far, has a quarter as many at twice the length and the crown is
/// covered the same. (The stock rule for scattered things, a sixteenth as many at four
/// times the size, leaves sheets over a metre long at 30 m, which read as paddles.)
fn share_out(count: usize, detail: Detail) -> (usize, f64) {
  let coarser = detail.spread();

  (
    nearest(real(count) * detail.quality / coarser),
    coarser.sqrt(),
  )
}

/// Adds the leaves of a crown to `mesh`, shared out along its twigs by their length.
/// At the coarser levels there are fewer, larger sheets over the same twigs.
pub(super) fn add_leaves(
  mesh: &mut Mesh,
  crown: &Crown<'_>,
  look: &LeafLook,
  detail: Detail,
  rng: &mut Mulberry32,
) {
  let (wanted, larger) = share_out(look.count, detail);
  let total: f64 = crown.twigs.iter().map(|twig| twig.length()).sum();

  if wanted == 0 || total <= 0.0 {
    return;
  }

  let per_metre = real(wanted) / total;
  let mut owed = 0.0;

  for twig in crown.twigs {
    // Carry the fraction of a leaf each twig is owed on to the next, so the total is
    // kept whatever the twigs' lengths.
    owed += twig.length() * per_metre;

    let here = nearest(owed);

    owed -= real(here);

    for _ in 0..here {
      let (on_twig, heading) = twig.at(between(rng, BARE_FOOT, 1.0));
      let aside = spoke(heading, between(rng, 0.0, std::f64::consts::TAU));
      let at = on_twig + aside * (SHOOT_REACH * larger * rng.next_f64());
      let outward = (at - crown.center).unit_or(Vec3::Y);
      let along =
        (aside + (heading + outward) * FORWARD_LEAN - Vec3::Y * look.droop).unit_or(aside);
      let skyward = outward + Vec3::Y;
      let face = (skyward - along * along.dot(skyward)).unit_or(along.any_square());
      let height_share =
        ((at.y - crown.foot) / (crown.top - crown.foot).max(f64::MIN_POSITIVE)).clamp(0.0, 1.0);
      let depth_share =
        ((at - crown.center).length() / crown.radius.max(f64::MIN_POSITIVE)).clamp(0.0, 1.0);
      let light = (LOWEST_LIGHT + (1.0 - LOWEST_LIGHT) * height_share)
        * (INNER_LIGHT + (1.0 - INNER_LIGHT) * depth_share)
        * between(rng, 1.0 - LEAF_VARIETY, 1.0 + LEAF_VARIETY);
      let length = look.length * larger * between(rng, 1.0 - SIZE_VARIETY, 1.0 + SIZE_VARIETY);

      Leaf {
        base: at,
        along,
        face,
        length,
        width: length * look.slender,
        fold: LEAF_FOLD,
        normal: (face * (1.0 - NORMAL_OUTWARD)
          + outward * NORMAL_OUTWARD
          + Vec3::Y * NORMAL_UPWARD)
          .unit_or(outward),
        color: scale(look.color, light),
        wind: 1.0,
      }
      .add_to(mesh);
    }
  }
}
