//! Which of a living thing's own colours a part takes.

/// Which colour of the one drawn a part is dyed with: the same mesh serves a townsman in
/// russet and one in green, a fawn deer and a grey one. A renderer multiplies the part's
/// own colour (its shading, kept near white for a dyed part) by the colour the drawn
/// thing gives for the slot. [`Dye::Own`] keeps the part's own colour: leather, iron,
/// straw, an eye.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Dye {
  /// The part's own colour.
  Own,
  /// Skin, or an animal's coat.
  Skin,
  /// Hair, or an animal's belly and underparts.
  Hair,
  /// A tunic, smock or gown.
  Tunic,
  /// Hose and breeches.
  Hose,
  /// A cloak, a hood or a cap.
  Cloak,
  /// Whatever else a figure carries in its own colour: an apron, a lantern's glass, a
  /// bird's back.
  Accent,
  /// The iris of an eye, which each person has in their own colour.
  Eye,
}

impl Dye {
  /// Every slot a drawn thing gives a colour for, in the order of their numbers from 1.
  pub const SLOTS: [Self; 7] = [
    Self::Skin,
    Self::Hair,
    Self::Tunic,
    Self::Hose,
    Self::Cloak,
    Self::Accent,
    Self::Eye,
  ];

  /// The dye's number, as a vertex carries it: 0 for the part's own colour, then 1 to 7
  /// in the order of [`Dye::SLOTS`].
  #[must_use]
  pub fn number(self) -> u8 {
    match self {
      Self::Own => 0,
      Self::Skin => 1,
      Self::Hair => 2,
      Self::Tunic => 3,
      Self::Hose => 4,
      Self::Cloak => 5,
      Self::Accent => 6,
      Self::Eye => 7,
    }
  }
}
