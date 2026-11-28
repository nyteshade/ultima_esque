//! How a hedge has grown: clipped square, or a field's hedgerow left to grow.

use rules::hedge_runs::{HEDGE_GROWTH, HEDGE_LOW};

use crate::number::{nearest, whole};

/// How finely a field hedgerow's height is rounded, in metres: a quarter metre. The rule
/// gives every stretch its own height between 1.5 and 2.5 m, and one model is built for
/// each quarter metre rather than one for each stretch, so the model book shares them.
pub(crate) const HEIGHT_STEP: f64 = 0.25;

/// How a hedge has grown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HedgeGrowth {
  /// Clipped square and level, as round a garden or a churchyard.
  Clipped,
  /// A field's hedgerow, laid and left to grow: a billowing, uneven mass of hawthorn,
  /// blackthorn and hazel. Which of [`HedgeGrowth::STRETCHES`] individuals it is: each
  /// has its own gap, tall hawthorn or tree in it. Its height is rounded to
  /// [`HEIGHT_STEP`] metres, so five models serve every stretch.
  Grown {
    /// Which individual, 0 to [`HedgeGrowth::STRETCHES`] - 1.
    stretch: u8,
    /// How tall it stands, in steps of [`HEIGHT_STEP`] metres: 6 to 10, that is 1.5 to
    /// 2.5 m.
    height: u8,
  },
}

impl HedgeGrowth {
  /// How many individuals of a field's hedgerow there are: enough that the stretches
  /// with a tree, a tall hawthorn or a gap in them stay odd (five in twelve), each drawn
  /// instanced, at 12 models × 4 levels.
  pub const STRETCHES: u8 = 12;

  /// The lowest a field hedgerow stands, in steps of [`HEIGHT_STEP`] metres: 1.5 m, the
  /// rule's `HEDGE_LOW`.
  pub const LOWEST: u8 = 6;

  /// The highest a field hedgerow stands, in steps of [`HEIGHT_STEP`] metres: 2.5 m, the
  /// rule's `HEDGE_LOW + HEDGE_GROWTH`.
  pub const HIGHEST: u8 = 10;

  /// How many heights a field hedgerow is built at: five, from 1.5 to 2.5 m.
  pub const HEIGHTS: usize = (Self::HIGHEST - Self::LOWEST) as usize + 1;

  /// The individual a field's stretch of hedge is, by how tall the rule
  /// (`rules::hedge_runs`) says it has grown: `tall` metres, from `HEDGE_LOW` to
  /// `HEDGE_LOW + HEDGE_GROWTH`. The rule draws its height from the stretch's place, so
  /// the individual follows the place as well. The height is rounded to the nearest
  /// [`HEIGHT_STEP`], so a stretch of any height is drawn from one of five models.
  #[must_use]
  pub fn of_field(tall: f64) -> Self {
    let share = ((tall - HEDGE_LOW) / HEDGE_GROWTH).clamp(0.0, 1.0);
    let stretch = whole(share * f64::from(Self::STRETCHES)).min(usize::from(Self::STRETCHES) - 1);
    let height =
      nearest(tall / HEIGHT_STEP).clamp(usize::from(Self::LOWEST), usize::from(Self::HIGHEST));

    Self::Grown {
      stretch: u8::try_from(stretch).unwrap_or(0),
      height: u8::try_from(height).unwrap_or(Self::LOWEST),
    }
  }

  /// How tall a grown stretch stands, in metres: its height in steps of [`HEIGHT_STEP`].
  pub(super) fn height_of(height: u8) -> f64 {
    f64::from(height) * HEIGHT_STEP
  }

  /// The height in steps of [`HEIGHT_STEP`] metres that a share of the rule's range
  /// comes to, kept within the range.
  pub(super) fn steps_at(share: f64) -> u8 {
    let step = nearest((HEDGE_LOW + HEDGE_GROWTH * share) / HEIGHT_STEP);

    u8::try_from(step.clamp(usize::from(Self::LOWEST), usize::from(Self::HIGHEST)))
      .unwrap_or(Self::LOWEST)
  }
}
