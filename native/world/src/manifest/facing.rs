//! A landmark's `facing` entry.

use std::f64::consts::FRAC_PI_4;

use serde::{Deserialize, Serialize};

/// Which way a landmark's front looks. A settlement's gate is in its front, and its walls
/// stand square to the map, so a settlement faces one of the four cardinal ways; a lone
/// landmark may face any of the eight. Same list as `FACINGS` in
/// `tools/sites/facing.mjs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Facing {
  /// Down the map, toward greater y: how every model is built.
  South,
  /// Between south and east.
  SouthEast,
  /// Toward greater x.
  East,
  /// Between east and north.
  NorthEast,
  /// Up the map.
  North,
  /// Between north and west.
  NorthWest,
  /// Toward lesser x.
  West,
  /// Between west and south.
  SouthWest,
}

impl Facing {
  /// Every facing, in the order of the turn that carries a front that looks south round
  /// to it: an eighth of a turn each, toward the east first.
  pub const ALL: [Self; 8] = [
    Self::South,
    Self::SouthEast,
    Self::East,
    Self::NorthEast,
    Self::North,
    Self::NorthWest,
    Self::West,
    Self::SouthWest,
  ];

  /// The facing as the manifest writes it, such as `south-east`.
  #[must_use]
  pub fn name(self) -> &'static str {
    match self {
      Self::South => "south",
      Self::SouthEast => "south-east",
      Self::East => "east",
      Self::NorthEast => "north-east",
      Self::North => "north",
      Self::NorthWest => "north-west",
      Self::West => "west",
      Self::SouthWest => "south-west",
    }
  }

  /// How many eighths of a turn toward the east carry a front that looks south round to
  /// this facing.
  #[must_use]
  pub fn eighths(self) -> u8 {
    match self {
      Self::South => 0,
      Self::SouthEast => 1,
      Self::East => 2,
      Self::NorthEast => 3,
      Self::North => 4,
      Self::NorthWest => 5,
      Self::West => 6,
      Self::SouthWest => 7,
    }
  }

  /// The rotation about the vertical that looks this way, in radians: what the
  /// landmark's `rotation` holds.
  #[must_use]
  pub fn turn(self) -> f64 {
    f64::from(self.eighths()) * FRAC_PI_4
  }

  /// True for south, east, north and west: the ways a settlement's gate can look.
  #[must_use]
  pub fn is_cardinal(self) -> bool {
    self.eighths().is_multiple_of(2)
  }

  /// One step this way on the map, east and south: each -1, 0 or 1.
  #[must_use]
  pub fn step(self) -> (i8, i8) {
    match self {
      Self::South => (0, 1),
      Self::SouthEast => (1, 1),
      Self::East => (1, 0),
      Self::NorthEast => (1, -1),
      Self::North => (0, -1),
      Self::NorthWest => (-1, -1),
      Self::West => (-1, 0),
      Self::SouthWest => (-1, 1),
    }
  }
}
