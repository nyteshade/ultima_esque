//! How many of a building's laid pieces are built finely.

use crate::detail::Detail;
use crate::number::real;

/// The count the share is read from: of this many pieces at the stock quality up close,
/// [`Detail::count`] says how many a level and a quality allow.
const SAMPLE: usize = 1000;

/// The share of laid pieces (stones, tiles, boards) to build in their finer form, 0-1.
/// A piece is as large as the real thing whatever the budget, so quality cannot change
/// how many there are; it changes how many are given the extra faces of a cambered tile
/// or a stone with a drafted margin. Pieces are by far the most numerous things in a
/// building (a hall's roof has twenty thousand tiles), so up to the stock budget every
/// one is its plainest form; the share then rises to all of them at twice the budget.
/// Beyond the near level none are.
pub(in super::super) fn fine_share(detail: Detail) -> f64 {
  let budget = real(detail.count(SAMPLE)) / real(SAMPLE);

  (budget - 1.0).clamp(0.0, 1.0)
}
