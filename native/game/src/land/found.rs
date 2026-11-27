//! An answer from what the land has built, and whether it was all there.

/// What the land answered (`T`), and whether every landmark and model the question
/// reached was built: when not (`Making::OnlyBuilt` met something unbuilt), the answer
/// leaves those out and should be asked for again soon.
#[derive(Debug, Clone, PartialEq)]
pub struct Found<T> {
  /// The answer, without what was not built.
  pub items: T,
  /// True when nothing the question reached was left out.
  pub whole: bool,
}
