//! Whether asking the land for something may build what is not built yet.

/// Whether a question to the land may lay out a landmark or build a model it needs and
/// that is not built yet. The chunk builder's threads build; the frame's own thread
/// takes what is built and asks again later, for building a town's sixty models there
/// stopped the window for more than a second.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Making {
  /// Build whatever is missing and wait for it.
  Build,
  /// Answer from what is built already, leaving out the rest.
  OnlyBuilt,
}
