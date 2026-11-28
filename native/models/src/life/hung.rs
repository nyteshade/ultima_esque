//! What a part of a living thing hangs on and how it is coloured.

use super::dye::Dye;
use super::life_piece::LifePiece;

/// Where a part of a living thing hangs, and how it is told apart: the bone it moves
/// with, the dye it takes and the piece it belongs to. A part near a joint may follow a
/// second bone as well, by [`Hung::with_blend`], so the surface bends smoothly there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hung {
  /// The bone it moves with, as its place in the model's list. This is the first of the
  /// two bones it may follow, and the one its place is given from.
  pub bone: usize,
  /// The second bone it follows, as its place in the model's list; the same as
  /// [`Hung::bone`] when it follows one bone only.
  pub bone_b: usize,
  /// The second bone's share of the part's place, 0–255 meaning 0–1. The first bone's
  /// share is what is left.
  pub weight_b: u8,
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
      bone_b: bone,
      weight_b: 0,
      dye: Dye::Own,
      piece: LifePiece::Always,
    }
  }

  /// The same part, its place blended toward `bone_b` by `weight` of 255: a corner near a
  /// joint, which follows the bone above the joint and the bone below it at once. A
  /// `weight` of 0 leaves the part on its own bone, as it was.
  #[must_use]
  pub const fn with_blend(self, bone_b: usize, weight: u8) -> Self {
    Self {
      bone_b,
      weight_b: weight,
      ..self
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
