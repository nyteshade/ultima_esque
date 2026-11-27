//! One model at seven steps of detail: the four levels and a rung between each two.

use crate::model::Model;

use super::detail::Detail;
use super::lod::Lod;
use super::lod_chain::HALF_STEP;
use super::lod_rung::LodRung;

/// One model built seven times over, each rung twice as coarse as the one before it and
/// meant for twice the distance: from 0, 15, 30, 60, 120, 240 and 480 m. The first,
/// third, fifth and seventh rungs are the four levels of a [`crate::LodChain`]; the
/// others lie between. A chain steps fourfold, so near the far end of each of its bands
/// a model has up to sixteen times the triangles its size on screen can show; a ladder
/// halves that waste. A renderer that picks a level by size on screen can use every
/// rung: `from_metres` is where each begins.
#[derive(Debug, Clone, PartialEq)]
pub struct LodLadder {
  /// The rungs, nearest first.
  pub rungs: Vec<LodRung>,
}

impl LodLadder {
  /// Builds the ladder by asking `build` for each rung in turn at `quality`.
  #[must_use]
  pub fn build(quality: f64, build: impl Fn(Detail) -> Model) -> Self {
    let mut rungs = Vec::with_capacity(Lod::ALL.len() * 2 - 1);

    for lod in Lod::ALL {
      let steps: &[f64] = if lod == Lod::Horizon {
        &[1.0]
      } else {
        &[1.0, HALF_STEP]
      };

      for &coarser in steps {
        let detail = Detail::between(lod, quality, coarser);

        rungs.push(LodRung {
          from_metres: detail.from_metres(),
          coarsening: detail.coarsening(),
          model: build(detail),
        });
      }
    }

    Self { rungs }
  }

  /// How many triangles each rung has, nearest first.
  #[must_use]
  pub fn triangle_counts(&self) -> Vec<usize> {
    self
      .rungs
      .iter()
      .map(|rung| rung.model.triangle_count())
      .collect()
  }

  /// The rung to draw at `distance` metres from the eye: the farthest one that has
  /// begun. `None` only for a ladder with no rungs.
  #[must_use]
  pub fn at_distance(&self, distance: f64) -> Option<&LodRung> {
    self
      .rungs
      .iter()
      .rev()
      .find(|rung| distance >= rung.from_metres)
      .or(self.rungs.first())
  }
}
