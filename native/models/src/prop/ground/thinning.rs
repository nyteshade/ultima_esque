//! How a clump of blades or stalks is thinned out with distance.

use crate::detail::{Detail, Lod};
use crate::number::real;

/// How many blades stand in for a clump from the middle distance: four, crossed, read as
/// a tuft from every side.
const MIDDLE_BLADES: usize = 4;

/// How many blades stand in for a clump from far off and on the horizon: two, crossed,
/// the fewest that are not edge-on from any side.
const FAR_BLADES: usize = 2;

/// How many steps a blade is cut into along its length up close: three lets it curve.
const NEAR_STEPS: usize = 3;

/// How many steps a blade is cut into at the middle distance: two keeps its droop.
const MIDDLE_STEPS: usize = 2;

/// How a clump of blades is built at one level of detail.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Thinning {
  /// How many blades or stalks to build.
  pub(super) count: usize,
  /// How many steps each is cut into along its length.
  pub(super) steps: usize,
  /// How many times wider each is than up close, so the fewer cover what the many did.
  pub(super) widen: f64,
  /// True up close, where blades are creased and stalks carry leaves and awns.
  pub(super) fine: bool,
}

impl Thinning {
  /// The thinning for a clump of `near` blades at a level of detail. Grass stands in
  /// thousands, so beyond the near level a clump is a few crossed blades, each widened
  /// by as many times as there are fewer of them.
  pub(super) fn of(near: usize, detail: Detail) -> Self {
    let (count, steps) = match detail.lod {
      Lod::Near => (detail.count(near).max(MIDDLE_BLADES), NEAR_STEPS),
      Lod::Middle => (MIDDLE_BLADES.min(near), MIDDLE_STEPS),
      Lod::Far | Lod::Horizon => (FAR_BLADES.min(near), 1),
    };

    Self {
      count,
      steps,
      widen: if detail.is_near() {
        1.0
      } else {
        real(near) / real(count.max(1))
      },
      fine: detail.is_near(),
    }
  }
}
