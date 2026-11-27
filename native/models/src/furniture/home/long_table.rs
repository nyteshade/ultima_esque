//! A long trestle table for a hall.

use super::super::extent::Extent;
use super::super::kit::Kit;
use super::super::piece_extent::TABLE_HEIGHT;
use super::table::table;

/// Depth of a hall's long table, in metres: 0.85. Diners sat along both sides of the
/// lower tables, and a board under three feet keeps dishes within everyone's reach.
const DEPTH: f64 = 0.85;

/// The room a long table `length` metres long takes.
pub(in crate::furniture) fn long_table_extent(length: f64) -> Extent {
  Extent::floor(length, DEPTH, TABLE_HEIGHT)
}

/// A long trestle table, `length` metres along x: boards on as many trestles as its
/// length needs.
pub(in crate::furniture) fn long_table(kit: &mut Kit, length: f64) {
  table(kit, length, DEPTH);
}
