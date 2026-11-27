//! The bolt of the last strike and where it fell.

use rules::weather::Bolt;

/// The bolt of the last strike, laid when lightning struck, and where it stands: its foot
/// for the eye it was struck round, which it keeps however the eye moves after, as
/// bolt.js keeps its mesh where `strike` put it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Strike {
  /// The bolt's path (`rules::weather::Bolt::lay`).
  pub(super) bolt: Bolt,
  /// Its foot, in meters east, up and south (`Bolt::foot`).
  pub(super) foot: [f64; 3],
}
