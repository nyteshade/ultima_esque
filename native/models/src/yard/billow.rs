//! One billow of a hedgerow or a hedgerow tree's crown: a rounded mass of twigs and
//! leaves, drawn as a lumpy ball stretched to its size and clothed in leaves.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::shape::lump;

use crate::landmark::kit::{Chance, Kit, ball_fullness};

/// How lumpy a billow is, as a share of its size: the bunched growth of one shrub.
const LUMPINESS: f64 = 0.3;

/// How many times a billow's ball is cut finer up close: twice, 320 faces; one fewer at
/// each level, to the 20 faces of the far level.
const CUTS: u32 = 2;

/// The lowest a leaf grows on a billow, as the height of the ball's way out (−1 at its
/// foot, 1 at its top): the underside of a hedge is dark twigs and shade.
const LOWEST_LEAF: f64 = -0.35;

/// The power in Knud Thomsen's approximation of an ellipsoid's surface.
const THOMSEN: f64 = 1.6075;

/// One billow: a ball of growth stretched to `reach` metres each way about `middle`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Billow {
  /// Its middle, in metres in the model.
  pub(super) middle: Vec3,
  /// How far it reaches along x, up and along z, in metres.
  pub(super) reach: Vec3,
  /// Which of the hedgerow's shrubs it is, as an index into its leaf colours.
  pub(super) shrub: usize,
  /// The seed of its lumps.
  pub(super) seed: u32,
  /// The point the way out of the plant is measured from: the hedge's line at the
  /// ground for a billow of the hedge, the crown's middle for a hedgerow tree's.
  pub(super) core: Vec3,
  /// The plant's long axis, one metre long, which the way out is taken square to: the
  /// hedge's line for a billow of the hedge, nothing for a crown, which has no axis.
  pub(super) along: Vec3,
}

impl Billow {
  /// The way out of the plant at `at`, one metre long: from the plant's core, square to
  /// its long axis. A hedge is a long lump, so the way out of it is radial from its line
  /// — level on a flank, up over its top — and a crown, which has no axis, is radial from
  /// its middle. It never points down: the underside of a billow is lit as its flank is,
  /// not as a thing hanging under the hedge.
  pub(super) fn outward(&self, at: Vec3) -> Vec3 {
    let from_core = at - self.core;
    let across = from_core - self.along * from_core.dot(self.along);

    Vec3::new(across.x, across.y.max(0.0), across.z).unit_or(Vec3::Y)
  }

  /// Its top, in metres above the ground.
  pub(super) fn top(&self) -> f64 {
    self.middle.y + self.reach.y
  }

  /// About how much leafy surface it shows, in square metres: the outside of its upper
  /// two thirds.
  pub(super) fn area(&self) -> f64 {
    let Vec3 { x, y, z } = self.reach;

    // The surface of an ellipsoid, by Thomsen's formula: within about 1% of the true
    // area for any shape.
    let mean = ((x * y).powf(THOMSEN) + (x * z).powf(THOMSEN) + (y * z).powf(THOMSEN)) / 3.0;

    4.0 * std::f64::consts::PI * mean.powf(1.0 / THOMSEN) * (1.0 - LOWEST_LEAF) / 2.0
  }

  /// Adds its body: the lumpy ball, painted `paint`, its corners lit as a leaf's are:
  /// each corner's own normal leant out of the plant by `outward` and upward, so that the
  /// billow lights as one rounded mass from every side. Its places are not touched.
  pub(super) fn add_leant(
    &self,
    kit: &mut Kit,
    paint: &Paint,
    outward: impl Fn(Vec3, Vec3) -> Vec3,
  ) {
    let cuts = kit.cuts(CUTS);
    // A coarse ball's faces lie inside its sphere: drawn fuller, it covers as much.
    let reach = self.reach * ball_fullness(cuts);
    let ball = lump(1.0, cuts, LUMPINESS, self.seed)
      .bent(|point| Vec3::new(point.x * reach.x, point.y * reach.y, point.z * reach.z))
      .moved(self.middle);

    kit.add_leant(&ball, paint, Shading::Round, outward);
  }

  /// A place on its outside where a leaf grows, drawn by `chance`, and which way the
  /// surface faces there.
  pub(super) fn leaf_place(&self, chance: &mut Chance) -> (Vec3, Vec3) {
    let up = chance.between(LOWEST_LEAF, 1.0);
    let round = (1.0 - up * up).max(0.0).sqrt();
    let angle = chance.angle();
    let way = Vec3::new(round * angle.cos(), up, round * angle.sin());
    let Vec3 { x, y, z } = self.reach;

    (
      self.middle + Vec3::new(way.x * x, way.y * y, way.z * z),
      Vec3::new(way.x / x, way.y / y, way.z / z),
    )
  }
}
