//! The foot of a trunk: how it flares into its roots.

use std::f64::consts::TAU;

use crate::number::real;

/// The fewest sides a lobe of a foot can be drawn with: a crest, a trough and the two
/// flanks between.
const SIDES_PER_LOBE: usize = 4;

/// How many places round the trunk a foot's lobes are sampled at to find their mean
/// reach.
const MEAN_SAMPLES: usize = 64;

/// How a trunk widens toward the ground, and how that widening gathers into the lobes
/// that run out as roots (or, on a rainforest tree, into buttresses).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::prop::tree) struct Foot {
  /// How much wider the whole foot is at the ground than the trunk above it, as a share
  /// of the trunk's radius.
  pub(in crate::prop::tree) swell: f64,
  /// How much farther a lobe's crest stands out at the ground, as a share of the
  /// trunk's radius.
  pub(in crate::prop::tree) lobe_reach: f64,
  /// How many lobes there are: one a main root.
  pub(in crate::prop::tree) lobes: usize,
  /// How narrow a lobe is: the power its round wave is raised to. 1 is a gentle swell;
  /// 12 is a plank.
  pub(in crate::prop::tree) sharpness: f64,
  /// The height over which the flare falls to 1/e of what it is at the ground, in
  /// metres.
  pub(in crate::prop::tree) height: f64,
  /// Where the first lobe points, in radians round the trunk.
  pub(in crate::prop::tree) turn: f64,
}

impl Foot {
  /// How far the skin stands out at `angle` radians round the trunk and `height` metres
  /// above the ground, as a multiple of the trunk's radius: 1 well above the foot.
  /// Below the ground the foot is as it is at the ground.
  pub(in crate::prop::tree) fn stands(&self, angle: f64, height: f64) -> f64 {
    let fade = (-height.max(0.0) / self.height.max(f64::MIN_POSITIVE)).exp();

    1.0 + fade * (self.swell + self.lobe_reach * self.lobe(angle))
  }

  /// As [`Foot::stands`], for a trunk of `sides` flat sides: with fewer than four sides
  /// to a lobe the lobes cannot be drawn, and the foot is given their mean reach all
  /// round instead, so that a coarse trunk's foot covers the ground a fine one's does.
  pub(in crate::prop::tree) fn stands_cut(&self, angle: f64, height: f64, sides: usize) -> f64 {
    if sides >= self.lobes * SIDES_PER_LOBE {
      return self.stands(angle, height);
    }

    let mean = (0..MEAN_SAMPLES)
      .map(|sample| self.lobe(self.turn + TAU * real(sample) / real(MEAN_SAMPLES)))
      .sum::<f64>()
      / real(MEAN_SAMPLES);
    let fade = (-height.max(0.0) / self.height.max(f64::MIN_POSITIVE)).exp();

    1.0 + fade * (self.swell + self.lobe_reach * mean)
  }

  /// How much of a lobe there is at `angle`: 1 on a crest, 0 midway between two.
  fn lobe(&self, angle: f64) -> f64 {
    let wave = (1.0 + (real(self.lobes) * (angle - self.turn)).cos()) / 2.0;

    wave.powf(self.sharpness)
  }

  /// The angle of lobe number `lobe`'s crest, in radians round the trunk.
  pub(in crate::prop::tree) fn crest(&self, lobe: usize) -> f64 {
    self.turn + TAU * real(lobe) / real(self.lobes.max(1))
  }
}
