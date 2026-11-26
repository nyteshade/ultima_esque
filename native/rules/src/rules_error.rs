//! Everything that can go wrong asking a rule about a place, or for a place to go into.

use std::error::Error;
use std::fmt::{Display, Formatter, Result as FmtResult};

use crate::interiors::place_side::LONGEST_SIDE;
use world::WorldError;
use world::js_number::number_text;

/// Why a rule could not answer: it was asked about something of the world that is not
/// there, or for a place that no key or plan gives. Where the JavaScript rule has been given the same refusal it throws a
/// `RangeError` with the same words (`renderer/terrain-id-at.js`), and a number in them is
/// written as JavaScript writes it (`world::js_number::number_text`): `Infinity`, `1e+21`,
/// `1e-7`, and `0` for negative zero.
#[derive(Debug)]
pub enum RulesError {
  /// The world has no terrain at the point, because a coordinate is not a finite number.
  NoTerrainThere {
    /// The point asked about, across the map, in tiles.
    x: f64,
    /// The point asked about, down the map, in tiles.
    y: f64,
  },
  /// The world's grid names a terrain the manifest does not list.
  TerrainNotListed {
    /// The terrain index found in the grid.
    index: u8,
    /// How many terrains the manifest lists.
    listed: usize,
  },
  /// The world holds no materials for a vertex: its position is not a whole number
  /// inside the grid.
  NoMaterialThere {
    /// The vertex asked about, as its row-major position in the grid.
    vertex: f64,
    /// How many vertices the materials grid holds.
    held: usize,
  },
  /// The world has no speed class at the point, because a coordinate is not a finite
  /// number.
  NoSpeedClassThere {
    /// The point asked about, across the map, in tiles.
    x: f64,
    /// The point asked about, down the map, in tiles.
    y: f64,
  },
  /// The world's walk grid names a speed class the manifest does not list.
  SpeedClassNotListed {
    /// The speed class index found in the grid.
    index: u8,
    /// How many speed classes the manifest lists.
    listed: usize,
  },
  /// A place's key names no dungeon and no planned place. The JavaScript throws an
  /// `Error` with the same words (`readPlaceKey` in `renderer/interiors/place-key.js`).
  NoPlan(String),
  /// A place's key is a dungeon's or a planned place's, but a part of it is not what
  /// such a key holds: a style that is no style, a climate that is no climate, a seed or
  /// a level that is not a whole number, or a part too many. The JavaScript throws an
  /// `Error` with the same words (`readPlaceKey`).
  MalformedKey(String),
  /// A place's plan puts something solid where the avatar appears on entering. The
  /// JavaScript throws a `RangeError` with the same words (`standingRoom` in
  /// `renderer/interiors/standing-room.js`).
  SolidAtEntry {
    /// What the place is called.
    title: String,
    /// Where the avatar appears, along x, in meters.
    x: f64,
    /// Where the avatar appears, along z, in meters.
    z: f64,
  },
  /// A side of a place, or of a thing in one, is not a length: it is not a finite
  /// number, or is longer than any place (`interiors::place_side::LONGEST_SIDE`). The
  /// JavaScript throws a `RangeError` with the same words (`placeSide` in
  /// `renderer/interiors/place-side.js`).
  NoSuchSide {
    /// What the side is, as the refusal names it: `A room's depth`.
    what: &'static str,
    /// The side asked about, in meters.
    side: f64,
  },
  /// The world's own data is at fault: a colour that is not `#rrggbb`, a chunk of props
  /// the manifest does not list, grids that do not fit the manifest's sizes.
  World(WorldError),
}

impl Display for RulesError {
  fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
    match self {
      Self::NoTerrainThere { x, y } => write!(
        f,
        "no terrain at ({}, {}): both coordinates must be finite numbers",
        number_text(*x),
        number_text(*y)
      ),
      Self::TerrainNotListed { index, listed } => write!(
        f,
        "the grid names terrain {index}, and the manifest lists only {listed} terrains"
      ),
      Self::NoMaterialThere { vertex, held } => write!(
        f,
        "no materials at vertex {}, expected a whole number below {held}",
        number_text(*vertex)
      ),
      Self::NoSpeedClassThere { x, y } => write!(
        f,
        "no speed class at ({}, {}): both coordinates must be finite numbers",
        number_text(*x),
        number_text(*y)
      ),
      Self::SpeedClassNotListed { index, listed } => write!(
        f,
        "the grid names speed class {index}, and the manifest lists only {listed} speed classes"
      ),
      Self::NoPlan(key) => write!(f, "No plan for a place called \"{key}\""),
      Self::MalformedKey(key) => write!(
        f,
        "The key \"{key}\" is not dungeon:<cave|crypt>:<seed>:<level> or \
         <place>[@<seed>[@<climate>]] with whole numbers"
      ),
      Self::SolidAtEntry { title, x, z } => write!(
        f,
        "The {title} has something solid at {},{}, where the avatar appears on entering",
        number_text(*x),
        number_text(*z)
      ),
      Self::NoSuchSide { what, side } => write!(
        f,
        "{what} is {} m: it must be a finite number of meters, no more than {}",
        number_text(*side),
        number_text(LONGEST_SIDE)
      ),
      Self::World(source) => write!(f, "{source}"),
    }
  }
}

impl Error for RulesError {
  fn source(&self) -> Option<&(dyn Error + 'static)> {
    match self {
      Self::World(source) => Some(source),
      _ => None,
    }
  }
}

impl From<WorldError> for RulesError {
  fn from(source: WorldError) -> Self {
    Self::World(source)
  }
}
