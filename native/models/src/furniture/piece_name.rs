//! Names for the pieces of furniture, and one of each to show.

use super::piece::Piece;

/// Colour of a sample blanket. Same value as the first of `BLANKETS` in
/// `renderer/interiors/rooms/cottage.js`.
const SAMPLE_RED: [u8; 3] = [0x8a, 0x3b, 0x34];

/// Colour of a sample banner and throne cloth. Same value as the great hall's livery in
/// `renderer/interiors/rooms/great-hall.js`.
const SAMPLE_BLUE: [u8; 3] = [0x2f, 0x4f, 0x6a];

impl Piece {
  /// One of each piece at a usual size, for lists and sweeps.
  pub const SAMPLES: [Self; 30] = [
    Self::Hearth {
      width: 1.8,
      height: 2.6,
    },
    Self::Table {
      width: 1.6,
      depth: 0.8,
    },
    Self::Bench { width: 1.5 },
    Self::Stool,
    Self::Bed {
      blanket: SAMPLE_RED,
    },
    Self::Barrel,
    Self::Crate { side: 0.6 },
    Self::Counter { width: 3.0 },
    Self::Shelves,
    Self::Rug {
      width: 2.4,
      depth: 1.6,
      color: SAMPLE_RED,
    },
    Self::Candle,
    Self::Tableware,
    Self::Throne { color: SAMPLE_BLUE },
    Self::Pillar {
      height: 5.0,
      radius: 0.4,
    },
    Self::Altar,
    Self::Rack,
    Self::Brazier,
    Self::Sconce { lit: true },
    Self::Banner { color: SAMPLE_BLUE },
    Self::Tomb,
    Self::Bones,
    Self::Boulder,
    Self::Stalagmite,
    Self::Mushrooms,
    Self::Chest,
    Self::Sack,
    Self::Millstones,
    Self::Trough,
    Self::HayPile,
    Self::Lantern,
  ];

  /// A plain name for the piece, for lists and file names.
  #[must_use]
  pub fn name(&self) -> &'static str {
    match self {
      Self::Hearth { .. } => "hearth",
      Self::Table { .. } => "table",
      Self::Bench { .. } => "bench",
      Self::Stool => "stool",
      Self::Bed { .. } => "bed",
      Self::Barrel => "barrel",
      Self::Crate { .. } => "crate",
      Self::Counter { .. } => "counter",
      Self::Shelves => "shelves",
      Self::Rug { .. } => "rug",
      Self::Candle => "candle",
      Self::Tableware => "tableware",
      Self::Throne { .. } => "throne",
      Self::Pillar { .. } => "pillar",
      Self::Altar => "altar",
      Self::Rack => "rack",
      Self::Brazier => "brazier",
      Self::Sconce { .. } => "sconce",
      Self::Banner { .. } => "banner",
      Self::Tomb => "tomb",
      Self::Bones => "bones",
      Self::Boulder => "boulder",
      Self::Stalagmite => "stalagmite",
      Self::Mushrooms => "mushrooms",
      Self::Chest => "chest",
      Self::Sack => "sack",
      Self::Millstones => "millstones",
      Self::Trough => "trough",
      Self::HayPile => "hay-pile",
      Self::Lantern => "lantern",
    }
  }
}
