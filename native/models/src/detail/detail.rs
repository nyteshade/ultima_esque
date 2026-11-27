//! How finely to build a model: the level it is for and how generous to be.

use crate::number::{nearest, real};

use super::lod::Lod;

/// The fewest sides anything round is given: a triangle in plan still encloses a volume.
const FEWEST_SIDES: usize = 3;

/// Height of the picture the levels are worked out for, in pixels: the built-in panel of
/// the machine the native renderer is built on (3456 × 2234, in
/// `docs/native-renderer-plan.md`).
pub const SCREEN_PIXELS_TALL: f64 = 2234.0;

/// The camera's field of view from top to bottom, in degrees, that the levels are worked
/// out for. Sixty is the usual figure for a third-person game; a wider view makes things
/// smaller on screen, so the levels are then generous rather than mean.
pub const FIELD_OF_VIEW_DEGREES: f64 = 60.0;

/// A feature under this many pixels across is not worth its triangles: at two pixels a
/// thing is a dot whose shape cannot be told.
const SMALLEST_SEEN_PIXELS: f64 = 2.0;

/// How finely a generator should build: which level of detail, and a quality that scales
/// every triangle budget. Generators ask it how many sides to give a round thing, how
/// many of a scattered thing to make, and whether a small feature is worth building.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Detail {
  /// The level being built.
  pub lod: Lod,
  /// How generous to be: 1 is the stock budget, 2 about twice the triangles, 0.5 about
  /// half. Raise it while frame time holds.
  pub quality: f64,
  /// How many times coarser than its level to build, 1 or more: 1 is the level itself,
  /// 2 the rung halfway to the next level (see [`crate::LodLadder`]). A generator need
  /// not read it: every budget this type hands out already allows for it.
  pub coarser: f64,
}

impl Detail {
  /// The level `lod` at the stock quality of 1.
  #[must_use]
  pub fn stock(lod: Lod) -> Self {
    Self {
      lod,
      quality: 1.0,
      coarser: 1.0,
    }
  }

  /// The level `lod` at a given quality.
  #[must_use]
  pub fn new(lod: Lod, quality: f64) -> Self {
    Self {
      lod,
      quality: if quality.is_finite() && quality > 0.0 {
        quality
      } else {
        1.0
      },
      coarser: 1.0,
    }
  }

  /// The level `lod` at a given quality, built `coarser` times coarser than the level
  /// itself (never less than 1): a rung between `lod` and the next level.
  #[must_use]
  pub fn between(lod: Lod, quality: f64, coarser: f64) -> Self {
    Self {
      coarser: if coarser.is_finite() {
        coarser.max(1.0)
      } else {
        1.0
      },
      ..Self::new(lod, quality)
    }
  }

  /// How many times coarser than [`Lod::Near`] this is built: the level's own 1, 4, 16
  /// or 64, times [`Detail::coarser`].
  #[must_use]
  pub fn coarsening(&self) -> f64 {
    self.lod.coarsening() * self.coarser
  }

  /// The nearest distance this is drawn from, in metres: the level's own (0, 30, 120,
  /// 480) for the level itself, and in proportion to the coarsening for a rung between
  /// two levels (15 m for the rung twice as coarse as near, 60 and 240 for the next).
  #[must_use]
  pub fn from_metres(&self) -> f64 {
    if self.coarser > 1.0 {
      Lod::Middle.from_metres() / Lod::Middle.coarsening() * self.coarsening()
    } else {
      self.lod.from_metres()
    }
  }

  /// How many sides to give something round that has `near` sides up close. Each level
  /// halves it (see [`Lod`]); quality scales it by its square root, since a round thing
  /// is cut both round and along. Never under three.
  #[must_use]
  pub fn sides(&self, near: usize) -> usize {
    nearest(real(near) * (self.quality / self.coarsening()).sqrt()).max(FEWEST_SIDES)
  }

  /// How many bands to cut something into along its length, when it has `near` up close:
  /// as [`Detail::sides`], but it may fall to one.
  #[must_use]
  pub fn bands(&self, near: usize) -> usize {
    nearest(real(near) * (self.quality / self.coarsening()).sqrt()).max(1)
  }

  /// How many of a scattered thing (leaves, blades, roof tiles) to make when there are
  /// `near` up close. Each level is seen from four times as far, where a thing sixteen
  /// times the area covers the same pixels, so the count falls sixteenfold and
  /// [`Detail::spread`] says how much larger to make each one. May fall to zero.
  #[must_use]
  pub fn count(&self, near: usize) -> usize {
    let coarsening = self.coarsening();

    nearest(real(near) * self.quality / (coarsening * coarsening))
  }

  /// How many times larger to make each scattered thing than it is up close, so that the
  /// fewer of them [`Detail::count`] allows cover the same ground: 1, 4, 16, 64.
  #[must_use]
  pub fn spread(&self) -> f64 {
    self.coarsening()
  }

  /// How many times to cut a ball finer when it is cut `near` times up close: one fewer
  /// per level, since each cut doubles the sides round it.
  #[must_use]
  pub fn cuts(&self, near: u32) -> u32 {
    near.saturating_sub(u32::try_from(self.lod.rank()).unwrap_or(u32::MAX))
  }

  /// The smallest feature worth building at this level, in metres: what covers
  /// [`SMALLEST_SEEN_PIXELS`] at the nearest distance the level is drawn from. Nothing is
  /// too small up close; then about 3 cm, 12 cm and half a metre.
  #[must_use]
  pub fn smallest_shown(&self) -> f64 {
    let metres_per_pixel_at_one_metre =
      2.0 * (FIELD_OF_VIEW_DEGREES.to_radians() / 2.0).tan() / SCREEN_PIXELS_TALL;

    self.from_metres() * metres_per_pixel_at_one_metre * SMALLEST_SEEN_PIXELS
  }

  /// True when a feature `size` metres across is worth building at this level.
  #[must_use]
  pub fn shows(&self, size: f64) -> bool {
    size >= self.smallest_shown()
  }

  /// True for the level seen up close, itself and not a coarser rung of it.
  #[must_use]
  pub fn is_near(&self) -> bool {
    self.lod == Lod::Near && self.coarser <= 1.0
  }
}
