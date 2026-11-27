//! The rung a tree's stand-in on the horizon is measured against.

use crate::detail::{Detail, LodChain};

/// How finely the rung just before the horizon is built at `quality`: the far level
/// built twice as coarse, drawn from 240 m. A stand-in on the horizon takes over from
/// this rung where the renderer changes, so its reach, its cover and its colour are
/// measured against this rung and not against the far level a rung earlier, which has
/// twice the cards and covers more.
pub(super) fn before_horizon(quality: f64) -> Detail {
  LodChain::rung_detail(LodChain::RUNGS - 2, quality)
}
