//! What is underfoot at a point.

/// What the avatar stands on. Mirrors the `surface` of a `Footing` in collision.js.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
  /// The ground itself: the seabed, in the sea. The only one of the three that slopes.
  Ground,
  /// The top of an ice floe, which is level.
  Ice,
  /// The deck of a bridge, which is level.
  Deck,
}

impl Surface {
  /// The surface's name as collision.js spells it.
  #[must_use]
  pub fn id(self) -> &'static str {
    match self {
      Self::Ground => "ground",
      Self::Ice => "ice",
      Self::Deck => "deck",
    }
  }
}
