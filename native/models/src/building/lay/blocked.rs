//! A part of a sheet nothing is laid on.

/// A rectangle of a sheet that is left bare: an opening with its dressings, a stair's
/// hole in a floor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in super::super) struct Blocked {
  /// Where it starts along the sheet, in metres.
  pub(in super::super) from: f64,
  /// Where it ends along the sheet.
  pub(in super::super) to: f64,
  /// Its lower edge up the sheet, in metres.
  pub(in super::super) low: f64,
  /// Its upper edge.
  pub(in super::super) high: f64,
}
