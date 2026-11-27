//! What a part of a living thing hangs on and how it is coloured.

use super::dye::Dye;
use super::life_piece::LifePiece;

/// Where a part of a living thing hangs, and how it is told apart: the bone it moves
/// with, the dye it takes and the piece it belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hung {
  /// The bone it moves with, as its place in the model's list.
  pub bone: usize,
  /// The drawn thing's colour it takes.
  pub dye: Dye,
  /// The piece it belongs to.
  pub piece: LifePiece,
}

impl Hung {
  /// A part on `bone`, in its own colour, that every one has.
  #[must_use]
  pub const fn on(bone: usize) -> Self {
    Self {
      bone,
      dye: Dye::Own,
      piece: LifePiece::Always,
    }
  }

  /// The same part dyed with `dye`.
  #[must_use]
  pub const fn dyed(self, dye: Dye) -> Self {
    Self { dye, ..self }
  }

  /// The same part as one of `piece`.
  #[must_use]
  pub const fn of(self, piece: LifePiece) -> Self {
    Self { piece, ..self }
  }
}
