//! Where the picture is taken from.

/// Which camera a run starts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewKind {
  /// Behind the avatar, orbiting and zooming.
  Third,
  /// Through the avatar's eyes.
  First,
  /// A camera that flies freely, with no avatar: phase 1's.
  Fly,
}

impl ViewKind {
  /// Every kind with the name the command line uses for it.
  pub const NAMES: [(&'static str, Self); 3] = [
    ("third", Self::Third),
    ("first", Self::First),
    ("fly", Self::Fly),
  ];

  /// The view of this name, or `None` if there is no such view.
  #[must_use]
  pub fn named(name: &str) -> Option<Self> {
    Self::NAMES
      .iter()
      .find(|(known, _)| *known == name)
      .map(|(_, view)| *view)
  }
}
