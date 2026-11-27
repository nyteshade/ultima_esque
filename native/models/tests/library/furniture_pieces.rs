//! The pieces of furniture the tests sweep: one of each, and the sized ones again.

use models::Piece;

/// How many sample pieces there are: one of each kind of furniture.
pub(crate) const SAMPLE_PIECES: usize = 76;

/// How many more pieces the sweeps build: the parameterised ones again at the sizes
/// rooms ask for.
pub(crate) const SIZED_PIECES: usize = 44;

/// A colour for the pieces that take one.
pub(crate) const GREEN: [u8; 3] = [0x4a, 0x6a, 0x4a];

/// Every sample piece, and the parameterised ones again at the sizes rooms ask for.
pub(crate) fn pieces() -> Vec<Piece> {
  let mut all = Piece::SAMPLES.to_vec();

  all.extend([
    Piece::Hearth {
      width: 2.2,
      height: 3.0,
    },
    Piece::Hearth {
      width: 1.4,
      height: 2.4,
    },
    Piece::Table {
      width: 2.6,
      depth: 1.1,
    },
    Piece::Table {
      width: 1.2,
      depth: 0.7,
    },
    Piece::Table {
      width: 1.2,
      depth: 4.5,
    },
    Piece::Bench { width: 2.4 },
    Piece::Bench { width: 0.8 },
    Piece::Crate { side: 0.8 },
    Piece::Crate { side: 0.45 },
    Piece::Counter { width: 5.5 },
    Piece::Counter { width: 2.0 },
    Piece::Rug {
      width: 3.4,
      depth: 2.0,
      color: GREEN,
    },
    Piece::Rug {
      width: 3.0,
      depth: 9.0,
      color: GREEN,
    },
    Piece::Pillar {
      height: 8.0,
      radius: 0.5,
    },
    Piece::Pillar {
      height: 5.5,
      radius: 0.3,
    },
    Piece::Sconce { lit: false },
    Piece::Throne { color: GREEN },
    Piece::Banner { color: GREEN },
    Piece::Bed { blanket: GREEN },
    Piece::BarCounter { width: 5.0 },
    Piece::BarCounter { width: 1.8 },
    Piece::Settle { width: 2.2 },
    Piece::Settle { width: 1.1 },
    Piece::Ladder { height: 2.4 },
    Piece::Ladder { height: 5.0 },
    Piece::Pallet { blanket: GREEN },
    Piece::Dais {
      width: 2.4,
      depth: 2.0,
    },
    Piece::Dais {
      width: 8.0,
      depth: 3.0,
    },
    Piece::CookingHearth {
      width: 1.8,
      height: 2.4,
    },
    Piece::CookingHearth {
      width: 2.8,
      height: 3.2,
    },
    Piece::StallPartition { length: 2.0 },
    Piece::StallPartition { length: 3.6 },
    Piece::Forge { height: 2.4 },
    Piece::Forge { height: 3.6 },
    Piece::LongTable { length: 2.4 },
    Piece::LongTable { length: 7.5 },
    Piece::HighTable { width: 1.8 },
    Piece::HighTable { width: 5.0 },
    Piece::Pew { width: 1.2 },
    Piece::Chandelier { chain: 0.3 },
    Piece::CoatPegs {
      width: 0.5,
      cloak: GREEN,
    },
    Piece::CoatPegs {
      width: 2.4,
      cloak: GREEN,
    },
    Piece::Tapestry {
      width: 1.2,
      drop: 2.2,
      top: 2.5,
      color: GREEN,
      border: GREEN,
    },
    Piece::Tapestry {
      width: 4.0,
      drop: 1.5,
      top: 3.2,
      color: GREEN,
      border: GREEN,
    },
  ]);
  all
}
