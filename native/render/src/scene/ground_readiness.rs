//! How much of the ground a frame waits for.

/// Whether a frame is drawn with whatever ground is built, or waits for all of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroundReadiness {
  /// Draw what is built and leave the rest to the builder's threads: a running program,
  /// where a frame must not wait.
  AsItComes,
  /// Wait until every chunk within the view distance is built: a screenshot, and the first
  /// view of a bench, which must show the same ground every time.
  WholeView,
}
