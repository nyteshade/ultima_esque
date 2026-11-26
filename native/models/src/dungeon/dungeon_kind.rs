//! The two kinds of dungeon.

use crate::furniture::Piece;

/// What a dungeon is cut from, which decides its walls and what lies about in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DungeonKind {
  /// A natural cavern: rough rock, stalagmites, boulders, mushrooms.
  Cave,
  /// A built crypt: coursed walls, flagstones, pillars, tombs.
  Crypt,
}

/// Radius and height of the pillars that stand in a crypt, in metres. Same values as the
/// defaults of `renderer/interiors/furniture/pillar.js`, with the height taken up to the
/// crypt's roof.
const CRYPT_PILLAR: (f64, f64) = (0.4, 4.4);

impl DungeonKind {
  /// Both kinds.
  pub const ALL: [Self; 2] = [Self::Cave, Self::Crypt];

  /// A plain name for the kind, for lists and file names.
  #[must_use]
  pub fn name(self) -> &'static str {
    match self {
      Self::Cave => "cave",
      Self::Crypt => "crypt",
    }
  }

  /// Colour of the walls, as three sRGB bytes. Same values as `STYLES` in
  /// `renderer/interiors/dungeon/dungeon.js`.
  #[must_use]
  pub fn wall(self) -> [u8; 3] {
    match self {
      Self::Cave => [0x5c, 0x57, 0x50],
      Self::Crypt => [0x8f, 0x8a, 0x80],
    }
  }

  /// Colour of the floor. Same values as `STYLES` in dungeon.js.
  #[must_use]
  pub fn floor(self) -> [u8; 3] {
    match self {
      Self::Cave => [0x46, 0x42, 0x3c],
      Self::Crypt => [0x5f, 0x5a, 0x53],
    }
  }

  /// What may lie about in a room, each as likely as the next. Same lists as `dress` of
  /// `STYLES` in dungeon.js, in their order.
  #[must_use]
  pub fn dress(self) -> [Piece; 6] {
    let pillar = Piece::Pillar {
      height: CRYPT_PILLAR.1,
      radius: CRYPT_PILLAR.0,
    };

    match self {
      Self::Cave => [
        Piece::Stalagmite,
        Piece::Boulder,
        Piece::Mushrooms,
        Piece::Mushrooms,
        Piece::Stalagmite,
        Piece::Bones,
      ],
      Self::Crypt => [
        pillar,
        Piece::Tomb,
        Piece::Bones,
        Piece::Tomb,
        Piece::Crate { side: 0.8 },
        Piece::Bones,
      ],
    }
  }
}
