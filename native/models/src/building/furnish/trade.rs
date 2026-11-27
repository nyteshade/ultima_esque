//! The trade a shop follows, which decides what it sells and makes.

use crate::furniture::Piece;

use super::pieces::{grain_bin, packing_crate, small_box, tub};

/// A shopkeeper's trade.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Trade {
  /// Bread: flour in sacks, a dough trough.
  Baker,
  /// Candles and oil: tallow in barrels, boxes of dips.
  Chandler,
  /// Cloth: chests of bolts.
  Draper,
  /// Casks and tubs.
  Cooper,
}

impl Trade {
  /// Every trade.
  pub(super) const ALL: [Self; 4] = [Self::Baker, Self::Chandler, Self::Draper, Self::Cooper];

  /// What stands about the shop for sale, beside the shelves of goods.
  pub(super) fn wares(self) -> Vec<Piece> {
    match self {
      Self::Baker => vec![Piece::Sack, small_box(), Piece::Sack, grain_bin()],
      Self::Chandler => vec![Piece::Barrel, small_box(), small_box(), packing_crate()],
      Self::Draper => vec![Piece::Chest, Piece::Chest, small_box(), Piece::Chest],
      Self::Cooper => vec![Piece::Barrel, tub(), Piece::Barrel, Piece::Barrel],
    }
  }

  /// What the workroom behind the shop holds beside its work table.
  pub(super) fn works(self) -> Vec<Piece> {
    match self {
      Self::Baker => vec![Piece::Trough, Piece::Sack, Piece::Sack, grain_bin(), tub()],
      Self::Chandler => vec![
        Piece::Barrel,
        tub(),
        packing_crate(),
        Piece::Barrel,
        small_box(),
      ],
      Self::Draper => vec![
        Piece::Loom {
          weave: super::palette::BLANKETS[1],
        },
        Piece::SpinningWheel,
        Piece::Chest,
        packing_crate(),
        small_box(),
      ],
      Self::Cooper => vec![
        Piece::Barrel,
        Piece::Barrel,
        tub(),
        packing_crate(),
        Piece::Barrel,
      ],
    }
  }
}
