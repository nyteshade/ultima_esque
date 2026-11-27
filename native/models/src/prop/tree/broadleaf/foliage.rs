//! The leaves of a broadleaf: clusters of leaf cards on its youngest twigs.

use std::f64::consts::TAU;

use rules::color::{lerp, scale, srgb_to_linear};
use world::rng::{Mulberry32, hash_ints};

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::Mesh;
use crate::number::{hashable, index, nearest, real};
use crate::prop::tree::chance::{GOLDEN_ANGLE, between, spoke};
use crate::prop::tree::leaf::Leaf;

use super::envelope::{Envelope, any_direction};
use super::habit::Leaves;
use super::node::Node;

/// A twig bears leaves when it feeds no more twig ends than this: leaves stand on the
/// growth of the last few years, and a stem that has branched more than twice since is
/// older than that.
const LEAFY_TIPS: f64 = 3.0;

/// How bright the lowest leaves of a crown are beside the highest. Same value as the
/// `0.62` in `leafCrown` in `renderer/models/foliage.js`.
const LOWEST_LIGHT: f64 = 0.62;

/// How bright a leaf at the inner edge of the leafy shell is beside one on the crown's
/// outline: the crown shades its own inside.
const INNER_LIGHT: f64 = 0.55;

/// How much one cluster's brightness differs from the next, either way. Same value as
/// the `0.9 + 0.2 * rng()` in `leafCrown`.
const LEAF_VARIETY: f64 = 0.1;

/// How much the size of a leaf differs from the next, either way: leaves of one shoot
/// differ by about a quarter in length.
const SIZE_VARIETY: f64 = 0.25;

/// How far a leaf's lighting normal leans from its own face toward "out of the crown",
/// 0–1, so that the crown lights as one rounded mass and still glitters leaf by leaf.
const NORMAL_OUTWARD: f64 = 0.6;

/// How much a leaf's lighting normal leans upward. Same value as the `lerp(up, 0.25)`
/// in `leafCrown`.
const NORMAL_UPWARD: f64 = 0.25;

/// How far a leaf is folded along its midrib, as a share of its width.
const LEAF_FOLD: f64 = 0.18;

/// What a shoot's line is made of, as weights: out of the crown, upward, along its twig
/// and at random. A shoot grows to the light, which for a leaf on the crown's flank is
/// outward and up; its twig's own direction counts for less.
const SHOOT_LINE: [f64; 4] = [1.0, 0.55, 0.35, 0.45];

/// How far a cluster of leaves is pushed out of the crown from its twig, as a share of
/// the shoot's length: the whole of it. Shoots grow outward and bear their leaves at
/// their ends, so the leaves stand outside the wood.
pub(super) const SHOOT_OUTWARD: f64 = 1.0;

/// How far the wind moves the lowest leaves beside the highest, 0–1: a leaf's heave
/// follows its twig (the square of its height, as the wood's does) but every leaf
/// flutters a little whatever its height.
const LEAF_FLUTTER: f64 = 0.15;

/// A twig is on the crown's rim when it is at least this share of the way out from the
/// crown's middle to its outline: the outermost eighth, a little under a metre of a 7 m
/// crown, which is where the twigs that make the outline stand.
const RIM_DEPTH: f64 = 0.88;

/// The normal a leaf is lit by: its own `face` leant out of the crown (`outward`, one
/// metre long) and upward, so that the crown lights as one rounded mass and still
/// glitters leaf by leaf.
fn leaf_normal(face: Vec3, outward: Vec3) -> Vec3 {
  (face * (1.0 - NORMAL_OUTWARD) + outward * NORMAL_OUTWARD + Vec3::Y * NORMAL_UPWARD)
    .unit_or(outward)
}

/// The normal the leaves at a place where the way out of the crown is `outward` are
/// lit by, taken together: that of a leaf whose face is its shoot's line with nothing
/// of its twig's direction or of chance in it. What a crown's stand-in on the horizon
/// is lit by, so that it is as bright from every side as the leaves it replaces.
pub(super) fn crown_normal(outward: Vec3) -> Vec3 {
  let [out, up, _, _] = SHOOT_LINE;

  leaf_normal((outward * out + Vec3::Y * up).unit_or(outward), outward)
}

/// One leafy twig: where its leaves are gathered.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Spray {
  /// The middle of the twig's last step.
  pub(super) at: Vec3,
  /// The way the twig runs, one metre long.
  pub(super) heading: Vec3,
  /// Length of the step, in metres.
  pub(super) length: f64,
}

/// The leafy twigs of a grown tree: every step of growth young enough to bear leaves.
pub(super) fn sprays(nodes: &[Node]) -> Vec<Spray> {
  nodes
    .iter()
    .filter(|node| !node.bare && node.tips <= LEAFY_TIPS)
    .filter_map(|node| {
      let from = nodes.get(node.parent?)?.at;

      Some(Spray {
        at: from.lerp(node.at, 0.5),
        heading: (node.at - from).unit_or(Vec3::Y),
        length: (node.at - from).length(),
      })
    })
    .collect()
}

/// The crown a tree's leaves are laid in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Crown<'a> {
  /// Its leafy twigs.
  pub(super) sprays: &'a [Spray],
  /// The space it fills.
  pub(super) envelope: &'a Envelope,
  /// How deep its leafy shell is: the share of the way out at which it begins.
  pub(super) shade_depth: f64,
  /// Height of its lowest leaves, in metres.
  pub(super) foot: f64,
  /// Height of the tree, in metres.
  pub(super) top: f64,
}

impl Crown<'_> {
  /// The way out of the crown at `at`, one metre long.
  fn outward(&self, at: Vec3) -> Vec3 {
    (at - self.envelope.center).unit_or(Vec3::Y)
  }

  /// How much light reaches `at`, 0–1: less low in the crown and less deep in it.
  fn light(&self, at: Vec3) -> f64 {
    let height =
      ((at.y - self.foot) / (self.top - self.foot).max(f64::MIN_POSITIVE)).clamp(0.0, 1.0);
    let shell = (1.0 - self.shade_depth).max(f64::MIN_POSITIVE);
    let depth = ((self.envelope.depth(at) - self.shade_depth) / shell).clamp(0.0, 1.0);

    (LOWEST_LIGHT + (1.0 - LOWEST_LIGHT) * height) * (INNER_LIGHT + (1.0 - INNER_LIGHT) * depth)
  }

  /// How far the wind moves a leaf at `at`, 0–1.
  fn wind(&self, at: Vec3) -> f64 {
    let height = (at.y / self.top.max(f64::MIN_POSITIVE)).clamp(0.0, 1.0);

    LEAF_FLUTTER + (1.0 - LEAF_FLUTTER) * height * height
  }

  /// The line of a shoot at `at` on a twig running along `heading`.
  fn shoot_line(&self, at: Vec3, heading: Vec3, rng: &mut Mulberry32) -> Vec3 {
    let [out, up, along, random] = SHOOT_LINE;

    (self.outward(at) * out + Vec3::Y * up + heading * along + any_direction(rng) * random)
      .unit_or(Vec3::Y)
  }
}

/// One cluster of leaves to add: where its shoot ends, the shoot's line and what its
/// leaves are like.
struct Cluster {
  /// Where the leaves' stalks meet.
  base: Vec3,
  /// The shoot's line, one metre long.
  line: Vec3,
  /// How many leaves it has.
  leaves: usize,
  /// Length of a leaf, in metres.
  length: f64,
  /// How far a leaf stands off the shoot's line, in radians.
  splay: f64,
  /// Length of the stalk the leaves stand along in pairs, in metres; 0 when they all
  /// spring from one point.
  rachis: f64,
}

impl Cluster {
  /// Where leaf number `leaf` springs from and the way round the shoot's line it
  /// points, one metre long. Round a shoot's end leaves follow one another by the
  /// golden angle from `turn`; along a rachis they stand in pairs, left and right of
  /// it, with one at its end.
  fn leaf(&self, leaf: usize, turn: f64) -> (Vec3, Vec3) {
    if self.rachis <= 0.0 {
      return (
        self.base,
        spoke(self.line, turn + GOLDEN_ANGLE * real(leaf)),
      );
    }

    let pairs = self.leaves / 2;
    let aside = spoke(self.line, turn);

    if leaf >= pairs * 2 {
      return (self.base + self.line * self.rachis, self.line.cross(aside));
    }

    let along = self.rachis * real(leaf / 2 + 1) / real(pairs + 1);

    (
      self.base + self.line * along,
      if leaf.is_multiple_of(2) {
        aside
      } else {
        -aside
      },
    )
  }
}

/// One kind of a crown's leaves: its sun leaves or its shade leaves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Layer {
  /// How many there are beside the habit's number of leaves.
  pub(super) share: f64,
  /// How long each leaf is beside the habit's leaf.
  pub(super) size: f64,
  /// How bright the leaves are beside leaves in full light.
  pub(super) tone: f64,
  /// How far out along the shoot the clusters stand, as a share of its length.
  pub(super) out: f64,
}

/// Adds one kind of a crown's leaves to `mesh`, as clusters at the ends of shoots.
///
/// Up close every leaf is a card of its own size. Each coarser rung has half as many
/// clusters as the one before it, their leaves larger by the root of two, so that the
/// crown carries the same leaf area in half the cards: the same rosettes, fewer and
/// larger, with the same gaps between them at the crown's edge. A larger leaf is set
/// back by what it gained in length, so its tip reaches where the smaller ones' did
/// and the crown's outline stays where it was; and the twigs that make that outline
/// (the outermost, and those that reach farthest each way) keep a cluster each for as
/// long as there are clusters to give.
///
/// Every twig's leaves are drawn from a generator of the twig's own, started from
/// `seed` and the twig's place in the list, so that a twig's first cluster stands and
/// points the same way at every level of detail.
pub(super) fn add_leaves(
  mesh: &mut Mesh,
  crown: &Crown<'_>,
  look: &Leaves,
  layer: &Layer,
  detail: Detail,
  seed: u32,
) {
  if crown.sprays.is_empty() || look.cluster == 0 {
    return;
  }

  let coarser = detail.coarsening();
  let larger = coarser.sqrt();
  let clusters_each = real(look.count) * layer.share * detail.quality
    / (real(crown.sprays.len()) * real(look.cluster) * coarser);
  let (low, high) = crown.sprays.iter().fold(
    (
      Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY),
      Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
    ),
    |(low, high), spray| {
      let at = spray.at;

      (
        Vec3::new(low.x.min(at.x), low.y.min(at.y), low.z.min(at.z)),
        Vec3::new(high.x.max(at.x), high.y.max(at.y), high.z.max(at.z)),
      )
    },
  );
  let on_outline = |at: Vec3| {
    crown.envelope.depth(at) >= RIM_DEPTH
      || [
        at.x - low.x,
        high.x - at.x,
        at.z - low.z,
        high.z - at.z,
        high.y - at.y,
      ]
      .into_iter()
      .any(|from_face| from_face < look.shoot)
  };
  let (color, young) = (srgb_to_linear(look.color), srgb_to_linear(look.young));
  let splay = look.splay_degrees.to_radians();
  let mut owed = 0.0;

  for (at, spray) in crown.sprays.iter().enumerate() {
    // Carry the fraction of a cluster each twig is owed on to the next, so the whole
    // crown has the leaves its habit says whatever the number of twigs. A twig on the
    // outline takes its one cluster ahead of its turn, and the twigs after it wait.
    owed += clusters_each;

    let here = if owed < 0.5 && owed > -OUTLINE_DEBT && on_outline(spray.at) {
      1
    } else {
      nearest(owed)
    };

    owed -= real(here);

    let mut rng = Mulberry32::new(hash_ints(&[hashable(seed), hashable(index(at))]));

    for _ in 0..here {
      let on_twig = spray.at + spray.heading * (spray.length * (rng.next_f64() - 0.5));
      let aside =
        spoke(spray.heading, between(&mut rng, 0.0, TAU)) * (look.shoot * rng.next_f64().sqrt());
      let stands = on_twig + aside + crown.outward(on_twig) * (look.shoot * layer.out);
      let line = crown.shoot_line(stands, spray.heading, &mut rng);
      let length = look.length * layer.size * larger;
      let outward = crown.outward(stands);
      let cluster = Cluster {
        // (A compound leaf's stalk grew with its leaflets, and is set back with them by
        // half its own gain, its leaflets being spread along it.)
        base: stands
          - outward * ((length + look.rachis * layer.size * larger / 2.0) * (1.0 - 1.0 / larger)),
        line,
        leaves: look.cluster,
        length,
        splay,
        rachis: look.rachis * layer.size * larger,
      };
      let tone = layer.tone
        * crown.light(stands)
        * between(&mut rng, 1.0 - LEAF_VARIETY, 1.0 + LEAF_VARIETY);
      let shade = scale(lerp(color, young, rng.next_f64() * rng.next_f64()), tone);
      let turn = between(&mut rng, 0.0, TAU);
      let wind = crown.wind(stands);

      for leaf in 0..cluster.leaves {
        let (springs, round) = cluster.leaf(leaf, turn);
        let along = (cluster.line * cluster.splay.cos() + round * cluster.splay.sin()
          - Vec3::Y * look.hang)
          .unit_or(round);
        let face = (cluster.line - along * along.dot(cluster.line)).unit_or(along.any_square());
        let length = cluster.length * between(&mut rng, 1.0 - SIZE_VARIETY, 1.0 + SIZE_VARIETY);

        Leaf {
          base: springs,
          along,
          face,
          length,
          width: length * look.slender,
          fold: LEAF_FOLD,
          // Lit as a leaf facing up and out of the crown, whichever way its card lies:
          // the game lights a leaf by this from both sides and never turns it.
          normal: leaf_normal(face, outward),
          color: shade,
          wind,
        }
        .add_to(mesh);
      }
    }
  }
}

/// How many clusters ahead of their turn the twigs of a crown's outline may take
/// between them before they too must wait: enough that a whole side of the outline can
/// be served at once, few enough that the crown's leaf area stays what it is.
const OUTLINE_DEBT: f64 = 12.0;
