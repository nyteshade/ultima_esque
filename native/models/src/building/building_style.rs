//! The local way of building: what walls and roofs are made of and their colours.

use rules::interiors::climate::Climate;
use rules::interiors::regional_style;
use world::rng::Mulberry32;

use crate::mesh::Surface;
use crate::number::whole;

use super::materials::WallBuild;
use super::roof::{RidgeAxis, Roof, RoofForm, THATCH_PITCH, TILE_PITCH};

/// How a settlement builds: what a house's walls and roof are made of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuildingStyle {
  /// How the walls are built.
  pub build: WallBuild,
  /// Colour of the walls, as three sRGB bytes.
  pub wall: [u8; 3],
  /// Colour of the roof.
  pub roof: [u8; 3],
  /// What the roof is covered with.
  pub cover: Surface,
  /// True where roofs are flat, as in dry country.
  pub flat: bool,
}

/// The three ways temperate towns build, as (walls, roofs, timber). Same values as
/// `STYLES` in `renderer/interiors/rooms/town.js`: cream stone under red tile, grey
/// stone under slate, timber under thatch.
const TEMPERATE: [([&str; 3], [&str; 3], bool); 3] = [
  (
    ["#d8cdb4", "#cdbf9f", "#e0d6bf"],
    ["#9c4a34", "#8a3f2e", "#a85a3a"],
    false,
  ),
  (
    ["#c9c4b8", "#b9b3a6", "#d6d1c4"],
    ["#4f5d7a", "#5a6680", "#465068"],
    false,
  ),
  (
    ["#8a6a42", "#7a5c38", "#96744a"],
    ["#b89a52", "#a88a48", "#c2a45c"],
    true,
  ),
];

/// The red, green and blue of a `#rrggbb` colour, or mid grey for text that is not one.
fn hex_bytes(text: &str) -> [u8; 3] {
  let byte = |at: usize| {
    text
      .get(at..at + 2)
      .and_then(|pair| u8::from_str_radix(pair, 16).ok())
  };

  match (
    text.strip_prefix('#').map(str::len),
    byte(1),
    byte(3),
    byte(5),
  ) {
    (Some(6), Some(red), Some(green), Some(blue)) => [red, green, blue],
    _ => [0x80; 3],
  }
}

impl BuildingStyle {
  /// Cream stone under red tile: a temperate town's houses, when none of its three ways
  /// is asked for. Same values as the default wall and roof of
  /// `renderer/interiors/yard/building.js`.
  pub const TOWN: Self = Self {
    build: WallBuild::Stone,
    wall: [0xd8, 0xcd, 0xb4],
    roof: [0x9c, 0x4a, 0x34],
    cover: Surface::Tile,
    flat: false,
  };

  /// Grey castle stone under blue slate: a keep's own buildings. Same values as the
  /// great hall in `renderer/interiors/rooms/keep-yard.js`.
  pub const CASTLE: Self = Self {
    build: WallBuild::Stone,
    wall: [0xb3, 0xae, 0xa2],
    roof: [0x4f, 0x5d, 0x7a],
    cover: Surface::Tile,
    flat: false,
  };

  /// Pale stone under dark red tile: a citadel's. Same values as `pale` and `roof` in
  /// `renderer/interiors/rooms/citadel-yard.js`.
  pub const CITADEL: Self = Self {
    build: WallBuild::Stone,
    wall: [0xc3, 0xbd, 0xb0],
    roof: [0x6a, 0x2f, 0x3f],
    cover: Surface::Tile,
    flat: false,
  };

  /// Cream daub under golden thatch: a temperate village's cottages. Same values as the
  /// village's `look` in `renderer/models/landmarks/village.js`.
  pub const VILLAGE: Self = Self {
    build: WallBuild::Stone,
    wall: [0xc8, 0xb9, 0x96],
    roof: [0xb8, 0x9a, 0x52],
    cover: Surface::Thatch,
    flat: false,
  };

  /// Whitewashed stone under a red cap: a lighthouse. Same values as the tower and cap
  /// in `renderer/models/lighthouse.js`.
  pub const LIGHTHOUSE: Self = Self {
    build: WallBuild::Stone,
    wall: [0xe9, 0xe6, 0xde],
    roof: [0xb5, 0x35, 0x2a],
    cover: Surface::Metal,
    flat: false,
  };

  /// Cream stone under a dark boarded cap: a windmill. Same values as the tower and cap
  /// in `renderer/models/windmill.js`.
  pub const MILL: Self = Self {
    build: WallBuild::Stone,
    wall: [0xc9, 0xc1, 0xab],
    roof: [0x5d, 0x46, 0x30],
    cover: Surface::Wood,
    flat: false,
  };

  /// Weathered boards under a dark boarded roof: a shed, a stable. Same values as the
  /// stables in keep-yard.js.
  pub const BOARDED: Self = Self {
    build: WallBuild::Timber,
    wall: [0x8a, 0x6a, 0x42],
    roof: [0x5d, 0x46, 0x30],
    cover: Surface::Wood,
    flat: false,
  };

  /// How a house is built in a climate. Where the climate has a way of its own (dry
  /// country, the north, the snow, the jungle) every house follows it; in temperate
  /// country `seed` picks one of three ways, and in either case which of three wall and
  /// roof colours this house has.
  #[must_use]
  pub fn of_climate(climate: Climate, seed: u32) -> Self {
    let mut rng = Mulberry32::new(seed);
    let mut pick = |count: usize| whole(rng.next_f64() * crate::number::real(count)).min(count - 1);
    let (walls, roofs, timber, flat) = match regional_style(climate) {
      Some(regional) => (
        regional.walls,
        regional.roofs,
        regional.timber,
        regional.flat,
      ),
      None => {
        let (walls, roofs, timber) = TEMPERATE[pick(TEMPERATE.len())];

        (walls, roofs, timber, false)
      }
    };
    let cover = match (climate, timber, flat) {
      (_, _, true) => Surface::Earth,
      (Climate::Boreal | Climate::Cold, _, _) => Surface::Wood,
      (_, true, _) => Surface::Thatch,
      _ => Surface::Tile,
    };

    Self {
      build: match (timber, flat) {
        (true, _) => WallBuild::Timber,
        (false, true) => WallBuild::MudBrick,
        (false, false) => WallBuild::Stone,
      },
      wall: hex_bytes(walls[pick(walls.len())]),
      roof: hex_bytes(roofs[pick(roofs.len())]),
      cover,
      flat,
    }
  }

  /// The roof this style puts over a rectangular building `width` by `depth` metres: a
  /// flat one where roofs are flat, otherwise a gable with its ridge along the longer
  /// side, as steep as its covering needs.
  #[must_use]
  pub fn roof_over(&self, width: f64, depth: f64) -> Roof {
    let form = if self.flat {
      RoofForm::Flat
    } else {
      RoofForm::Gable {
        ridge: if width >= depth {
          RidgeAxis::AlongX
        } else {
          RidgeAxis::AlongZ
        },
        pitch_degrees: if self.cover == Surface::Thatch {
          THATCH_PITCH
        } else {
          TILE_PITCH
        },
      }
    };

    Roof {
      form,
      cover: self.cover,
    }
  }

  /// How thick this style builds an ordinary house wall, in metres: 0.45 for rubble
  /// stone (two faces and a core, 18 inches), 0.22 for a close-studded timber frame
  /// with daub panels, 0.4 for mud brick, 0.34 for fired brick, 0.2 for squared logs or
  /// a boarded frame.
  #[must_use]
  pub fn house_wall(&self) -> f64 {
    match self.build {
      WallBuild::Stone => STONE_HOUSE_WALL,
      WallBuild::Framed => FRAMED_HOUSE_WALL,
      WallBuild::MudBrick => MUD_BRICK_WALL,
      WallBuild::Brick => BRICK_WALL,
      WallBuild::Timber => TIMBER_WALL,
    }
  }
}

/// Thickness of a rubble stone house wall, in metres: 18 inches.
pub(super) const STONE_HOUSE_WALL: f64 = 0.45;

/// Thickness of a close-studded timber-framed house wall, in metres: 0.22. A frame of
/// 4-inch posts and a middle rail, with wattle and daub panels between them and a coat
/// of lime plaster on each face, comes to 0.15 to 0.25 m; 0.22 is the middle of that
/// range, and the thickness of the surviving framed houses of the 15th and 16th
/// centuries.
pub(super) const FRAMED_HOUSE_WALL: f64 = 0.22;

/// Thickness of a mud-brick wall, in metres: a brick and a half.
const MUD_BRICK_WALL: f64 = 0.4;

/// Thickness of a fired-brick house wall, in metres: a brick and a half, a header and a
/// stretcher of 9-inch bricks with their joint, 13.5 inches.
const BRICK_WALL: f64 = 0.34;

/// Thickness of a wall of squared logs or of boards on a frame, in metres.
const TIMBER_WALL: f64 = 0.2;
