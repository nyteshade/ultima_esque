//! One piece set out on a sheet.

/// One piece set out on a sheet by [`super::Coursing`]: a stone, a board, a flag.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in super::super) struct Laid {
  /// Where it starts along the sheet, in metres.
  pub(in super::super) from: f64,
  /// Where it ends along the sheet.
  pub(in super::super) to: f64,
  /// Its lower edge up the sheet, in metres.
  pub(in super::super) low: f64,
  /// Its upper edge.
  pub(in super::super) high: f64,
  /// Which course it lies in, the lowest being 0.
  pub(in super::super) course: usize,
  /// Its place in the course, counted from the start.
  pub(in super::super) place: usize,
}
