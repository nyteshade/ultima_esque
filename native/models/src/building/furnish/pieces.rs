//! The pieces rooms are furnished with, by what they are in the room. Where the
//! furniture library has no piece of its own for a thing yet, the nearest it has stands
//! in (and says so): this is the one place to change when a piece is added.

use crate::furniture::Piece;

/// Length of a settle or a hall bench, in metres: three sit on it.
const SETTLE: f64 = 1.6;

/// Size of a work table's top, in metres: a kitchen or a workshop table to stand at.
const WORK_TABLE: (f64, f64) = (1.5, 0.7);

/// Width of a hanging, how far it drops from its rod and the height of the rod in a
/// high room, in metres: a cloth a loom's width wide, hung above the reach of a
/// shoulder brushing past.
const TAPESTRY: (f64, f64, f64) = (1.8, 2.2, 3.4);

/// Side of a small box: a kit box, a box of candles, a pail's worth.
pub(super) const SMALL_BOX: f64 = 0.5;

/// Side of a packing crate, in metres.
pub(super) const CRATE: f64 = 0.7;

/// A bar counter `width` metres long.
pub(super) fn bar_counter(width: f64) -> Piece {
  Piece::BarCounter { width }
}

/// A cask on its stillage.
pub(super) fn cask() -> Piece {
  Piece::CaskStillage
}

/// A high-backed settle.
pub(super) fn settle() -> Piece {
  Piece::Settle { width: SETTLE }
}

/// A washstand.
pub(super) fn washstand() -> Piece {
  Piece::Washstand
}

/// An aumbry or a press: a tall cupboard.
pub(super) fn cupboard() -> Piece {
  Piece::Cupboard
}

/// A single bed.
pub(super) fn bed(blanket: [u8; 3]) -> Piece {
  Piece::Bed { blanket }
}

/// A straw pallet on the floor.
pub(super) fn pallet(blanket: [u8; 3]) -> Piece {
  Piece::Pallet { blanket }
}

/// A hanging for a room `headroom` metres high: its rod a hand under the ceiling or at
/// `TAPESTRY.2`, whichever is lower, the cloth hanging to a metre off the floor at most.
pub(super) fn hanging(color: [u8; 3], headroom: f64) -> Piece {
  let top = TAPESTRY.2.min(headroom - 0.2);

  Piece::Tapestry {
    width: TAPESTRY.0,
    drop: TAPESTRY.1.min(top - 1.0),
    top,
    color,
    border: super::palette::GOLD,
  }
}

/// A work table. (Stand-in: a trestle table.)
pub(super) fn work_table() -> Piece {
  Piece::Table {
    width: WORK_TABLE.0,
    depth: WORK_TABLE.1,
  }
}

/// A chair.
pub(super) fn chair() -> Piece {
  Piece::Chair
}

/// A pew `width` metres long.
pub(super) fn pew(width: f64) -> Piece {
  Piece::Pew { width }
}

/// A manger with its hay rack.
pub(super) fn manger() -> Piece {
  Piece::HayRack
}

/// A smith's quench trough.
pub(super) fn quench_trough() -> Piece {
  Piece::QuenchTrough
}

/// An anvil on its block.
pub(super) fn anvil() -> Piece {
  Piece::Anvil
}

/// A rack of tools on the wall.
pub(super) fn tool_rack() -> Piece {
  Piece::ToolRack
}

/// A stack of full sacks.
pub(super) fn sacks() -> Piece {
  Piece::SackStack
}

/// A grain ark.
pub(super) fn grain_bin() -> Piece {
  Piece::GrainBin
}

/// A rack of weapons.
pub(super) fn weapon_rack() -> Piece {
  Piece::Rack
}

/// A bucket of water.
pub(super) fn tub() -> Piece {
  Piece::Bucket
}

/// A small box of `SMALL_BOX`.
pub(super) fn small_box() -> Piece {
  Piece::Crate { side: SMALL_BOX }
}

/// A packing crate.
pub(super) fn packing_crate() -> Piece {
  Piece::Crate { side: CRATE }
}

/// A wheel of candles to hang in a room `headroom` metres high, and how far above the
/// floor its underside hangs: [`CHANDELIER_CLEAR`] up, on as long a chain as that
/// leaves. `None` for a room too low to hang one over people's heads.
pub(super) fn chandelier(headroom: f64) -> Option<(Piece, f64)> {
  let fixed = Piece::Chandelier { chain: 0.0 }.extent().height;
  let chain = headroom - CHANDELIER_CLEAR - fixed;

  (chain >= LEAST_CHAIN).then_some((Piece::Chandelier { chain }, CHANDELIER_CLEAR))
}

/// How far above the floor a chandelier's wheel hangs, in metres: out of reach of a
/// raised hand (2.2 m) and a pike carried upright through a hall.
const CHANDELIER_CLEAR: f64 = 2.8;

/// The shortest chain a chandelier hangs on, in metres: a link or two below the beam.
const LEAST_CHAIN: f64 = 0.2;
