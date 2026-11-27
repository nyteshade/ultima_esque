//! How a hedge has grown: clipped square, or a field's hedgerow left to grow.

use rules::hedge_runs::{HEDGE_GROWTH, HEDGE_LOW};

use crate::number::{real, whole};

/// How a hedge has grown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HedgeGrowth {
  /// Clipped square and level, as round a garden or a churchyard.
  Clipped,
  /// A field's hedgerow, laid and left to grow: a billowing, uneven mass of hawthorn,
  /// blackthorn and hazel. Which of [`HedgeGrowth::STRETCHES`] individuals it is: each
  /// is its own height, and some have a gap, a tall hawthorn or a tree in them.
  Grown {
    /// Which individual, 0 to [`HedgeGrowth::STRETCHES`] - 1, the lowest first.
    stretch: u8,
  },
}

impl HedgeGrowth {
  /// How many individuals of a field's hedgerow there are: enough that the stretches
  /// with a tree, a tall hawthorn or a gap in them stay odd (five in twelve), each drawn
  /// instanced, at 12 models × 4 levels.
  pub const STRETCHES: u8 = 12;

  /// The individual a field's stretch of hedge is, by how tall the rule
  /// (`rules::hedge_runs`) says it has grown: `tall` metres, from `HEDGE_LOW` to
  /// `HEDGE_LOW + HEDGE_GROWTH`. The rule draws its height from the stretch's place, so
  /// the individual follows the place as well.
  #[must_use]
  pub fn of_field(tall: f64) -> Self {
    let share = ((tall - HEDGE_LOW) / HEDGE_GROWTH).clamp(0.0, 1.0);
    let stretch = whole(share * f64::from(Self::STRETCHES)).min(usize::from(Self::STRETCHES) - 1);

    Self::Grown {
      stretch: u8::try_from(stretch).unwrap_or(0),
    }
  }

  /// Height of a grown stretch, in metres: the middle of its share of the rule's
  /// heights.
  pub(super) fn height_of(stretch: u8) -> f64 {
    HEDGE_LOW + HEDGE_GROWTH * (f64::from(stretch) + 0.5) / real(usize::from(Self::STRETCHES))
  }
}
