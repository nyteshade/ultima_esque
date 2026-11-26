//! An opening cut through a wall, and what fills it.

use super::door::DoorSize;
use super::wall_side::WallSide;

/// Which wall an opening is cut through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallRef {
  /// One of the four outside walls of a rectangular building.
  Outer(WallSide),
  /// The outside wall of a round tower.
  Round,
  /// An inside wall: its place in the plan's list of partitions.
  Partition(usize),
}

/// A window: how it is glazed and dressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowFill {
  /// True for a timber frame with glass; false for a bare slit in the stone.
  pub glazed: bool,
  /// True for a pair of shutters folded back against the outside wall.
  pub shutters: bool,
  /// True when a lamp burns behind it after dark.
  pub lit: bool,
}

/// What stands in an opening.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fill {
  /// A door, hung in a frame.
  Door(DoorSize),
  /// A window.
  Window(WindowFill),
  /// Nothing: an archway, or the mouth of a ruin.
  Open,
}

/// One opening cut through a wall of a building. The wall has no geometry inside it; the
/// same opening is seen from outside and from within.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Opening {
  /// The wall it is cut through.
  pub wall: WallRef,
  /// Which storey it is on, 0 being the ground floor.
  pub storey: usize,
  /// Where its middle is along the wall. For a wall that runs east–west (the front,
  /// the back, a partition along x) this is its x in the building, in metres; for one
  /// that runs north–south, its z. For a round tower it is an angle in radians, 0 at the
  /// front (south) and growing toward the east.
  pub along: f64,
  /// Height of its foot above the storey's floor, in metres: 0 for a door.
  pub sill: f64,
  /// Its width, in metres. On a round tower this is the width at the inside face, where
  /// the opening is narrowest.
  pub width: f64,
  /// Its height, in metres.
  pub height: f64,
  /// What stands in it.
  pub fill: Fill,
}

/// Height of a window's sill above the floor, in metres: 0.9, where the elbow of someone
/// standing rests, and the usual figure for a house.
pub const WINDOW_SILL: f64 = 0.9;

/// Width of a house window, in metres. Same value as the default `w` of `windowParts`
/// in `renderer/interiors/window.js`; two 45 cm casements.
pub const WINDOW_WIDTH: f64 = 0.9;

/// Height of a house window, in metres: from the 0.9 m sill to a head at 2.1 m, level
/// with the door heads.
pub const WINDOW_HEIGHT: f64 = 1.2;

/// Width of an arrow slit at the inside face, in metres: a hand's breadth outside
/// widened to let an archer stand in it.
pub const SLIT_WIDTH: f64 = 0.25;

/// Height of an arrow slit, in metres: the length of a drawn bow's travel.
pub const SLIT_HEIGHT: f64 = 1.3;

impl Opening {
  /// A doorway for a door of `size` at `along`, cut exactly to fit it.
  #[must_use]
  pub fn door(wall: WallRef, storey: usize, along: f64, size: DoorSize) -> Self {
    Self {
      wall,
      storey,
      along,
      sill: 0.0,
      width: size.opening_width(),
      height: size.opening_height(),
      fill: Fill::Door(size),
    }
  }

  /// A glazed house window at `along`, with or without shutters.
  #[must_use]
  pub fn window(wall: WallRef, storey: usize, along: f64, shutters: bool, lit: bool) -> Self {
    Self {
      wall,
      storey,
      along,
      sill: WINDOW_SILL,
      width: WINDOW_WIDTH,
      height: WINDOW_HEIGHT,
      fill: Fill::Window(WindowFill {
        glazed: true,
        shutters,
        lit,
      }),
    }
  }

  /// A taller glazed window of a hall or a chapel: `width` by `height` metres from a sill
  /// at `sill`.
  #[must_use]
  pub fn tall_window(
    wall: WallRef,
    storey: usize,
    along: f64,
    size: (f64, f64),
    sill: f64,
  ) -> Self {
    Self {
      wall,
      storey,
      along,
      sill,
      width: size.0,
      height: size.1,
      fill: Fill::Window(WindowFill {
        glazed: true,
        shutters: false,
        lit: true,
      }),
    }
  }

  /// An arrow slit at `along`: a bare unglazed opening in the stone.
  #[must_use]
  pub fn slit(wall: WallRef, storey: usize, along: f64) -> Self {
    Self {
      wall,
      storey,
      along,
      sill: WINDOW_SILL,
      width: SLIT_WIDTH,
      height: SLIT_HEIGHT,
      fill: Fill::Window(WindowFill {
        glazed: false,
        shutters: false,
        lit: false,
      }),
    }
  }

  /// True for a doorway or an open arch that reaches the floor: something to walk
  /// through.
  #[must_use]
  pub fn is_way_through(&self) -> bool {
    !matches!(self.fill, Fill::Window(_)) && self.sill == 0.0
  }

  /// The two ends of the opening along its wall: `along` less and plus half the width.
  #[must_use]
  pub fn span(&self) -> (f64, f64) {
    (self.along - self.width / 2.0, self.along + self.width / 2.0)
  }
}
