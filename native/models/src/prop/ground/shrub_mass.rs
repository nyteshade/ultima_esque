//! The rounded mass one clump of a shrub fills.

use crate::math::Vec3;
use crate::shape::Shape;

use super::dice::Dice;
use super::stone_ball::cube_ball;

/// How many swellings push a clump out of round.
const SWELLINGS: usize = 6;

/// How far a swelling pushes the clump out or in, as a share of its radius: enough that
/// no two shrubs have one outline, not so much that the head stops being round.
const LUMPINESS: f64 = 0.16;

/// How tightly a swelling is held to its own side of the clump: the power its
/// direction's agreement with a point's is raised to.
const FOCUS: i32 = 2;

/// The mass of one clump: an egg-shaped head standing on its stems, pushed out of round
/// by a few swellings. Leaves, twigs, the dark inside and the stand-in from far off are
/// all placed by it, so they agree at every level.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Mass {
  /// The middle of the head.
  pub(super) center: Vec3,
  /// Its radius on the level, in metres.
  pub(super) radius: f64,
  /// Half its height, in metres.
  pub(super) rise: f64,
  /// Each swelling: its direction, and how far it pushes as a share of the radius.
  swellings: Vec<(Vec3, f64)>,
}

impl Mass {
  /// A head of `radius` and half-height `rise` about `center`, with its own swellings.
  pub(super) fn new(center: Vec3, radius: f64, rise: f64, dice: &mut Dice) -> Self {
    Self {
      center,
      radius,
      rise,
      swellings: (0..SWELLINGS)
        .map(|_| (dice.direction(), dice.between(-LUMPINESS, LUMPINESS)))
        .collect(),
    }
  }

  /// The point `share` of the way from the head's middle to its outside along `toward`
  /// (one metre long): 1 is on the outside.
  pub(super) fn point(&self, toward: Vec3, share: f64) -> Vec3 {
    let push: f64 = self
      .swellings
      .iter()
      .map(|&(way, amount)| amount * toward.dot(way).max(0.0).powi(FOCUS))
      .sum();
    let reach = share * (1.0 + push);

    self.center
      + Vec3::new(
        toward.x * self.radius,
        toward.y * self.rise,
        toward.z * self.radius,
      ) * reach
  }

  /// How far `point` lies outside the head drawn at `share` of its size, as the shift
  /// that brings it back onto that skin along the way from the middle; nothing for a
  /// point inside.
  pub(super) fn overshoot(&self, point: Vec3, share: f64) -> Vec3 {
    let offset = point - self.center;
    let scaled = Vec3::new(
      offset.x / self.radius,
      offset.y / self.rise,
      offset.z / self.radius,
    );
    let toward = scaled.unit_or(Vec3::Y);
    let held = self.point(toward, share);

    if offset.length() > (held - self.center).length() {
      point - held
    } else {
      Vec3::ZERO
    }
  }

  /// The way out of the head at the point along `toward`, one metre long: what a leaf
  /// there faces.
  pub(super) fn outward(&self, toward: Vec3) -> Vec3 {
    Vec3::new(
      toward.x / self.radius,
      toward.y / self.rise,
      toward.z / self.radius,
    )
    .unit_or(Vec3::Y)
  }

  /// The head as a closed skin at `share` of its size, `cells` squares to a quarter of
  /// the way round.
  pub(super) fn skin(&self, share: f64, cells: usize) -> Shape {
    cube_ball(cells).bent(|point| self.point(point, share))
  }

  /// Height of the head's highest point, in metres, found on a skin of
  /// [`TOP_CELLS`] squares to a quarter turn.
  pub(super) fn top(&self) -> f64 {
    self
      .skin(1.0, TOP_CELLS)
      .points
      .iter()
      .fold(self.center.y, |top, point| top.max(point.y))
  }

  /// The area of the head's outside, in square metres, near enough: that of the
  /// ellipsoid it is pushed out of, by Thomsen's formula.
  pub(super) fn outside(&self) -> f64 {
    let mixed =
      (self.radius * self.radius).powf(THOMSEN) + 2.0 * (self.radius * self.rise).powf(THOMSEN);

    4.0 * std::f64::consts::PI * (mixed / 3.0).powf(1.0 / THOMSEN)
  }
}

/// The power in Knud Thomsen's formula for the area of an ellipsoid, which is within
/// 1.1% of the true area for any proportions.
const THOMSEN: f64 = 1.6075;

/// Squares to a quarter of the way round the skin a head's top is found on: its
/// swellings are a third of the way round across, so eight finds the top to a
/// millimetre or two.
const TOP_CELLS: usize = 8;
