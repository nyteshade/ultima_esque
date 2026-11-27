//! The relief of a kind of bark: ridges and furrows as geometry.

use std::f64::consts::TAU;

use crate::number::{nearest, real};
use crate::shape::scatter;

use super::bark_tube::Spot;

/// Seed of the wandering depth of a bark's furrows. Any fixed number serves.
const FURROW_SEED: u32 = 0x6675_7272;

/// The share of a furrow's depth that is the same all the way up a ridge (a third); the rest
/// wanders from point to point, which is what makes ridges break and run together.
const STEADY_SHARE: f64 = 0.3;

/// Sides a ridge and the furrow beside it take between them: one corner out, one in.
const SIDES_PER_RIDGE: usize = 2;

/// The fewest ridges a stem is given once it has any. Fewer than this and the "ridges"
/// are the corners of a polygon.
const FEWEST_RIDGES: usize = 5;

/// The bark of one kind of tree, as the eye reads it from a few metres: how far apart
/// its ridges stand round the stem and how deep the furrows between them are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::prop::tree) struct Bark {
  /// Distance from one ridge to the next round the stem, in metres.
  pub(in crate::prop::tree) ridge_spacing: f64,
  /// Depth of a furrow below the ridges beside it, in metres.
  pub(in crate::prop::tree) furrow_depth: f64,
  /// The thinnest stem that has ridges, as a radius in metres: young bark is smooth.
  pub(in crate::prop::tree) ridged_from: f64,
}

impl Bark {
  /// How many sides a stem of `radius` metres needs for its ridges to be geometry: two a
  /// ridge. `None` for a stem too thin to have ridges.
  pub(in crate::prop::tree) fn sides(&self, radius: f64) -> Option<usize> {
    let ridges = nearest(TAU * radius / self.ridge_spacing.max(f64::MIN_POSITIVE));

    (radius >= self.ridged_from && ridges >= FEWEST_RIDGES).then_some(ridges * SIDES_PER_RIDGE)
  }

  /// How far a point of the skin stands from the stem's middle, as a multiple of the
  /// radius, when the stem has `sides` sides: alternate sides are ridge and furrow, each
  /// furrow's depth wandering along the stem. A stem with too few sides for its ridges
  /// (a coarser level of detail) is round.
  pub(in crate::prop::tree) fn relief(&self, spot: &Spot, sides: usize) -> f64 {
    let Some(needed) = self.sides(spot.radius) else {
      return 1.0;
    };

    if sides < needed
      || !sides.is_multiple_of(SIDES_PER_RIDGE)
      || spot.side.is_multiple_of(SIDES_PER_RIDGE)
    {
      return 1.0;
    }

    let depth = self.furrow_depth / spot.radius.max(f64::MIN_POSITIVE);

    // The same furrow at the same station always has the same depth.
    let wander = scatter(
      crate::math::Vec3::new(real(spot.side), real(spot.station), 0.0),
      FURROW_SEED,
    );

    1.0 - depth * (STEADY_SHARE + (1.0 - STEADY_SHARE) * (wander + 1.0) / 2.0)
  }
}
