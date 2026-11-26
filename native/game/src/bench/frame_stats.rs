//! Mean, median, percentiles and worst of a set of times.

/// The 95th percentile, as a share.
const P95: f64 = 0.95;

/// The 99th percentile, as a share.
const P99: f64 = 0.99;

/// The median, as a share.
const MEDIAN: f64 = 0.5;

/// What a set of measurements came to. All in the unit the samples were in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameStats {
  /// How many samples there were.
  pub count: usize,
  /// Their sum divided by their number.
  pub mean: f64,
  /// The value half of them are at or below.
  pub median: f64,
  /// The value 95 in 100 are at or below.
  pub p95: f64,
  /// The value 99 in 100 are at or below.
  pub p99: f64,
  /// The largest.
  pub worst: f64,
}

impl FrameStats {
  /// The figures for `samples`, or `None` when there are none. Samples that are not numbers
  /// sort last and so show up as the worst.
  ///
  /// A percentile is the nearest-rank one: the smallest sample with at least that share of
  /// the samples at or below it. It is always one of the samples, never a blend of two.
  #[must_use]
  pub fn of(samples: &[f64]) -> Option<Self> {
    let mut sorted = samples.to_vec();

    sorted.sort_by(f64::total_cmp);

    let worst = *sorted.last()?;
    let count = sorted.len();
    #[expect(
      clippy::cast_precision_loss,
      reason = "a count of frames is far below 2^53, where the conversion is exact"
    )]
    let count_as_number = count as f64;
    let percentile = |share: f64| {
      // Rank from 1: the ceiling of share * count, at least 1.
      #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a whole number from 1 to count, which fits"
      )]
      let rank = (share * count_as_number).ceil().max(1.0) as usize;

      sorted.get(rank - 1).copied().unwrap_or(worst)
    };

    Some(Self {
      count,
      mean: sorted.iter().sum::<f64>() / count_as_number,
      median: percentile(MEDIAN),
      p95: percentile(P95),
      p99: percentile(P99),
      worst,
    })
  }
}
