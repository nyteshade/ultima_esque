//! A part of a living thing that one may have and another not.

/// A part that is shown only on the living things that have it: a skirt, a hat, a tool,
/// a pack. Everything else of a mesh is [`LifePiece::Always`]. A renderer is told, for each
/// thing it draws, which pieces it has, as a mask of bits ([`LifePiece::bit`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LifePiece {
  /// Shown on every one.
  Always,
  /// A long skirt or gown, to the ankle.
  Skirt,
  /// A hood drawn up, with its short cape.
  Hood,
  /// A wide straw hat.
  StrawHat,
  /// A close cap.
  Cap,
  /// A cloak hung from the shoulders.
  Cloak,
  /// A traveller's satchel and the lantern at the belt.
  Kit,
  /// A hoe, held at work.
  Hoe,
  /// Hair worn loose to the shoulder: the style `HairStyle::Loose` shows as.
  LongHair,
  /// An apron from the waist to the knee.
  Apron,
  /// A lantern carried in the hand.
  Lantern,
  /// A beard.
  Beard,
  /// A fishing rod.
  Rod,
  /// An iron helmet.
  Helm,
  /// A spear, held upright.
  Spear,
  /// A pack animal's load.
  Pack,
  /// Hair grown long and tied back.
  HairTied,
  /// Hair worn as a plait down the back.
  HairPlait,
  /// A receding hairline with a fringe left.
  HairReceding,
  /// A coif or kerchief over the hair, under any hat.
  Coif,
  /// Hair cut short, close to the head.
  HairCrop,
}

impl LifePiece {
  /// Every piece, in the order of their bits.
  pub const ALL: [Self; 21] = [
    Self::Always,
    Self::Skirt,
    Self::Hood,
    Self::StrawHat,
    Self::Cap,
    Self::Cloak,
    Self::Kit,
    Self::Hoe,
    Self::LongHair,
    Self::Apron,
    Self::Lantern,
    Self::Beard,
    Self::Rod,
    Self::Helm,
    Self::Spear,
    Self::Pack,
    Self::HairTied,
    Self::HairPlait,
    Self::HairReceding,
    Self::Coif,
    Self::HairCrop,
  ];

  /// The six hair styles, each a piece of its own. A person's model carries the hair of
  /// one style only, so the piece says which style's hair a corner is; a hood or a helm
  /// takes the piece off the look, and the hair is then not drawn at all.
  pub const HAIR: [Self; 6] = [
    Self::LongHair,
    Self::HairTied,
    Self::HairPlait,
    Self::HairReceding,
    Self::Coif,
    Self::HairCrop,
  ];

  /// The piece's number, as a vertex carries it: its place in [`LifePiece::ALL`], 0 for
  /// [`LifePiece::Always`].
  #[must_use]
  pub fn number(self) -> u8 {
    let place = Self::ALL
      .iter()
      .position(|piece| *piece == self)
      .unwrap_or(0);

    // Twenty-one pieces: the place fits a byte.
    u8::try_from(place).unwrap_or(0)
  }

  /// The piece's bit in a mask of the pieces a thing has: bit `n - 1` for piece number
  /// `n`, and none for [`LifePiece::Always`], which needs none.
  #[must_use]
  pub fn bit(self) -> u32 {
    match self.number() {
      0 => 0,
      number => 1 << (number - 1),
    }
  }

  /// The mask of a thing that has every piece in `pieces`.
  #[must_use]
  pub fn mask(pieces: &[Self]) -> u32 {
    pieces.iter().fold(0, |mask, piece| mask | piece.bit())
  }
}
