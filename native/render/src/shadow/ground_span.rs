//! The heights between which everything that casts or takes a shadow lies.

/// The lowest and the highest that anything in view reaches, in meters above sea level. A
/// shadow map need look no further toward the sun than where its light clears the highest,
/// nor further beyond than where it has sunk below the lowest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundSpan {
  /// Height of the lowest point.
  pub lowest_meters: f64,
  /// Height of the highest point.
  pub highest_meters: f64,
}

impl GroundSpan {
  /// A span that holds nothing yet: [`GroundSpan::with`] widens it. Fitting a map to it
  /// as it is gives the shallowest map there can be.
  pub const EMPTY: Self = Self {
    lowest_meters: f64::INFINITY,
    highest_meters: f64::NEG_INFINITY,
  };

  /// The span widened to hold heights from `lowest_meters` to `highest_meters` as well.
  #[must_use]
  pub fn with(self, lowest_meters: f64, highest_meters: f64) -> Self {
    Self {
      lowest_meters: self.lowest_meters.min(lowest_meters),
      highest_meters: self.highest_meters.max(highest_meters),
    }
  }
}
