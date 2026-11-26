//! The kinds of settlement there are layouts for.

/// What a settlement is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SiteKind {
  /// Cottages round a green, inside a low wall.
  Village,
  /// A walled town: streets, a square, a hall, a chapel, an inn, houses.
  Town,
  /// A keep: its tower, great hall, barracks and stables in a walled bailey.
  Keep,
  /// A citadel: a throne hall and its court inside high walls.
  Citadel,
  /// A pier with a boat alongside and sheds at its head.
  Harbour,
}

impl SiteKind {
  /// Every kind.
  pub const ALL: [Self; 5] = [
    Self::Village,
    Self::Town,
    Self::Keep,
    Self::Citadel,
    Self::Harbour,
  ];

  /// A plain name for the kind, for lists and file names.
  #[must_use]
  pub fn name(self) -> &'static str {
    match self {
      Self::Village => "village",
      Self::Town => "town",
      Self::Keep => "keep",
      Self::Citadel => "citadel",
      Self::Harbour => "harbour",
    }
  }
}
