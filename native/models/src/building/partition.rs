//! Inside walls.

/// Which way an inside wall or a flight of stairs runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
  /// East–west.
  AlongX,
  /// North–south.
  AlongZ,
}

/// How thick an inside wall is, in metres: a timber stud frame filled with wattle and
/// daub and plastered both sides comes to about six inches.
pub const PARTITION_THICKNESS: f64 = 0.15;

/// An inside wall dividing one storey: a straight run from one point to another, the
/// full height of the storey. Doorways are cut through it like any other opening.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Partition {
  /// Which storey it stands on.
  pub storey: usize,
  /// Which way it runs.
  pub axis: Axis,
  /// Where its middle line is: its z if it runs east–west, its x if north–south.
  pub at: f64,
  /// Where it starts along its run, in metres.
  pub from: f64,
  /// Where it ends along its run.
  pub to: f64,
}
