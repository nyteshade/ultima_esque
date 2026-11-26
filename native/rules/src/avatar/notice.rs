//! The short messages movement raises.

/// A short message for the HUD. Same texts as the `notice`s in avatar.js.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Notice {
  /// Nothing to say.
  #[default]
  None,
  /// The avatar asked to land over ground it cannot stand on.
  CannotLandHere,
  /// The avatar walked at a slope too steep to climb.
  TooSteep,
}

impl Notice {
  /// The words shown, or an empty string for nothing. Same strings as in avatar.js.
  #[must_use]
  pub fn text(self) -> &'static str {
    match self {
      Self::None => "",
      Self::CannotLandHere => "can't land here",
      Self::TooSteep => "too steep",
    }
  }
}
