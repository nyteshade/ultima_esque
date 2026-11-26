//! One model at all four levels of detail.

use crate::model::Model;

use super::detail::Detail;
use super::lod::Lod;

/// One model built four times over: near, middle, far and the stand-in for the horizon.
#[derive(Debug, Clone, PartialEq)]
pub struct LodChain {
  /// The model at each level, in the order of [`Lod::ALL`].
  pub levels: [Model; 4],
}

impl LodChain {
  /// Builds the chain by asking `build` for each level in turn at `quality`.
  #[must_use]
  pub fn build(quality: f64, build: impl Fn(Detail) -> Model) -> Self {
    Self {
      levels: Lod::ALL.map(|lod| build(Detail::new(lod, quality))),
    }
  }

  /// The model for one level.
  #[must_use]
  pub fn level(&self, lod: Lod) -> &Model {
    &self.levels[lod.rank()]
  }

  /// How many triangles each level has, nearest first.
  #[must_use]
  pub fn triangle_counts(&self) -> [usize; 4] {
    [
      self.levels[0].triangle_count(),
      self.levels[1].triangle_count(),
      self.levels[2].triangle_count(),
      self.levels[3].triangle_count(),
    ]
  }
}
