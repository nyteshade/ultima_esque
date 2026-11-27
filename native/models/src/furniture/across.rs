//! Which way a row of boards is laid.

/// The direction along which boards are laid side by side to make up a face.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Across {
  /// Side by side from west to east: upright boards in a front, or boards running
  /// north to south in a top.
  X,
  /// One above another: boards lying along a wall.
  Y,
  /// Side by side from north to south: boards running east to west in a top.
  Z,
}

impl Across {
  /// Which of a size's three measures (width, height, depth) the boards divide.
  pub(super) fn measure(self) -> usize {
    match self {
      Self::X => 0,
      Self::Y => 1,
      Self::Z => 2,
    }
  }
}
