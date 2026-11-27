//! One model at all four levels of detail, and the rungs between them.

use crate::model::Model;

use super::detail::Detail;
use super::lod::Lod;

/// How many times coarser the rung between two levels is than the nearer of them: two,
/// halfway (in the ratio) to the next level's four. Each rung is then twice as coarse
/// as the one before, drawn from twice as far, where the same thing is half the height
/// on screen.
pub(super) const HALF_STEP: f64 = 2.0;

/// How many rungs each level spans: the level itself and the rung after it, halfway to
/// the next level.
const RUNGS_PER_LEVEL: usize = 2;

/// One model built at the four levels (near, middle, far and the stand-in for the
/// horizon) and, unless it was put together from four levels alone, at the rung halfway
/// between each two: seven rungs in all, each twice as coarse as the one before and
/// meant for twice the distance (from 0, 15, 30, 60, 120, 240 and 480 m).
///
/// A renderer that walks [`LodChain::rung`] by size on screen draws a thing with at
/// most four times the triangles its size can show, where four levels alone step
/// fourfold and leave up to sixteen times.
#[derive(Debug, Clone, PartialEq)]
pub struct LodChain {
  /// The model at each level, in the order of [`Lod::ALL`].
  pub levels: [Model; 4],
  /// The model at the rung between each level and the next, nearest first: three of
  /// them, or none for a chain put together from its four levels alone (see
  /// [`LodChain::of_levels`]), whose rungs between then repeat the finer level.
  pub between: Vec<Model>,
}

impl LodChain {
  /// How many rungs a chain has: the four levels and one between each two.
  pub const RUNGS: usize = Lod::ALL.len() * RUNGS_PER_LEVEL - 1;

  /// Builds the chain by asking `build` for each level, and for each rung between two
  /// levels, at `quality`.
  #[must_use]
  pub fn build(quality: f64, build: impl Fn(Detail) -> Model) -> Self {
    Self {
      levels: Lod::ALL.map(|lod| build(Detail::new(lod, quality))),
      between: (0..Lod::ALL.len() - 1)
        .map(|level| build(Self::rung_detail(level * RUNGS_PER_LEVEL + 1, quality)))
        .collect(),
    }
  }

  /// A chain of the four levels alone, in the order of [`Lod::ALL`]: its rungs between
  /// two levels are the finer of the two.
  #[must_use]
  pub fn of_levels(levels: [Model; 4]) -> Self {
    Self {
      levels,
      between: Vec::new(),
    }
  }

  /// The model for one level.
  #[must_use]
  pub fn level(&self, lod: Lod) -> &Model {
    &self.levels[lod.rank()]
  }

  /// The model at one rung, 0 the nearest and [`LodChain::RUNGS`] less one the horizon:
  /// the even rungs are the four levels, the odd ones lie between. A rung between two
  /// levels that was not built is the finer level; a rung past the last is the last.
  #[must_use]
  pub fn rung(&self, rung: usize) -> &Model {
    let rung = rung.min(Self::RUNGS - 1);
    let level = rung / RUNGS_PER_LEVEL;
    let finer = &self.levels[level.min(self.levels.len() - 1)];

    if Self::is_level(rung) {
      finer
    } else {
      self.between.get(level).unwrap_or(finer)
    }
  }

  /// True when the chain was built at `rung` itself: every level, and a rung between
  /// two levels only if the chain has its rungs between. A rung it was not built at is
  /// drawn as the finer level.
  #[must_use]
  pub fn is_built_at(&self, rung: usize) -> bool {
    Self::is_level(rung) || self.between.get(rung / RUNGS_PER_LEVEL).is_some()
  }

  /// True when `rung` is one of the four levels, not a rung between two.
  fn is_level(rung: usize) -> bool {
    rung.is_multiple_of(RUNGS_PER_LEVEL)
  }

  /// The rung that is the level `lod` itself.
  #[must_use]
  pub fn rung_of(lod: Lod) -> usize {
    lod.rank() * RUNGS_PER_LEVEL
  }

  /// How finely a rung is built at `quality`: the level itself for an even rung, and
  /// the level [`HALF_STEP`] times coarser for the odd rung after it. A rung past the
  /// last is the last.
  #[must_use]
  pub fn rung_detail(rung: usize, quality: f64) -> Detail {
    let rung = rung.min(Self::RUNGS - 1);
    let lod = Lod::ALL
      .get(rung / RUNGS_PER_LEVEL)
      .copied()
      .unwrap_or(Lod::Horizon);
    let coarser = if Self::is_level(rung) { 1.0 } else { HALF_STEP };

    Detail::between(lod, quality, coarser)
  }

  /// The nearest distance a rung is drawn from, in metres, in the picture the levels
  /// are worked out for: 0, 15, 30, 60, 120, 240 and 480 (a renderer scales it by its
  /// own picture and detail setting, as it does [`Lod::from_metres`]).
  #[must_use]
  pub fn rung_from_metres(rung: usize) -> f64 {
    Self::rung_detail(rung, 1.0).from_metres()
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

  /// How many triangles each rung has, nearest first.
  #[must_use]
  pub fn rung_triangle_counts(&self) -> [usize; Self::RUNGS] {
    std::array::from_fn(|rung| self.rung(rung).triangle_count())
  }
}
