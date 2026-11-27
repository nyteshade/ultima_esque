//! How one house of a settlement is built: the settlement's own way of building, or one
//! of the other ways its country builds, picked for each plot.
//!
//! A settlement is built of what is to hand (one clay, one quarry, one wood), but a street
//! is not all one front: one householder limewashes the daub of a timber frame in plain
//! lime, the next tints it with ochre, a third builds in brick where the clay that fires
//! the roof tiles is dug. So each house keeps its settlement's roofing and picks its walls
//! from its country's ways, each as often as its weight.

use rules::interiors::climate::Climate;
use world::rng::Mulberry32;

use crate::mesh::Surface;
use crate::number::{real, whole};

use super::building_style::BuildingStyle;
use super::materials::WallBuild;

/// One way a house's walls may be built: how, in which colours (three sRGB bytes each),
/// and how many houses in a total of all the ways' weights are built so.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Way {
  /// How the walls are built; `None` for the settlement's own way.
  build: Option<WallBuild>,
  /// The colours the walls are finished in; empty for the settlement's own shade.
  walls: &'static [[u8; 3]],
  /// How often this way is picked, against the other ways' weights.
  weight: u32,
}

/// The settlement's own way of building in its own shade.
const OWN: &[[u8; 3]] = &[];

/// Limewash tinted with the earth pigments a village had to hand, over daub or render:
/// plain lime, lime with a little yellow ochre, a deeper ochre, red ochre (the "pink" of
/// East Anglia) and lime greyed with a little soot.
const LIMEWASH: &[[u8; 3]] = &[
  [0xec, 0xe7, 0xda],
  [0xe8, 0xdc, 0xb8],
  [0xdb, 0xc0, 0x84],
  [0xd9, 0xb3, 0x9f],
  [0xcf, 0xcc, 0xc2],
];

/// Brick fired from local clay: red, orange-red and the brown of a harder firing, as the
/// iron in the clay fires.
const BRICK: &[[u8; 3]] = &[[0x93, 0x4c, 0x36], [0xa1, 0x5d, 0x3e], [0x7a, 0x45, 0x35]];

/// Boards and logs of the north painted with the pigments that country used: the red of
/// its copper mines' slag (Falu red), yellow ochre, and tar-dark brown.
const PAINTED_BOARDS: &[[u8; 3]] = &[[0x80, 0x34, 0x27], [0xb3, 0x86, 0x40], [0x4f, 0x3b, 0x2b]];

/// A town of stone under tile: most houses a limewashed timber frame (a town house of
/// stone is framed in timber, as such houses were), many of the settlement's own stone,
/// and some of brick, which is fired in the same kilns from the same clay as the tiles.
const STONE_UNDER_TILE: [Way; 3] = [
  Way {
    build: Some(WallBuild::Framed),
    walls: LIMEWASH,
    weight: 5,
  },
  Way {
    build: None,
    walls: OWN,
    weight: 3,
  },
  Way {
    build: Some(WallBuild::Brick),
    walls: BRICK,
    weight: 2,
  },
];

/// A temperate settlement of timber under thatch: most houses a timber frame with
/// limewashed daub between its posts, the rest boarded as the settlement's own.
const TIMBER_UNDER_THATCH: [Way; 2] = [
  Way {
    build: Some(WallBuild::Framed),
    walls: LIMEWASH,
    weight: 3,
  },
  Way {
    build: None,
    walls: OWN,
    weight: 2,
  },
];

/// The north and the snow: logs left to weather as the settlement's own, and painted.
const LOGS: [Way; 2] = [
  Way {
    build: None,
    walls: OWN,
    weight: 3,
  },
  Way {
    build: Some(WallBuild::Timber),
    walls: PAINTED_BOARDS,
    weight: 2,
  },
];

/// Dry country: mud brick rendered in its own earth, and rendered and limewashed.
const MUD_BRICK: [Way; 2] = [
  Way {
    build: None,
    walls: OWN,
    weight: 3,
  },
  Way {
    build: Some(WallBuild::MudBrick),
    walls: LIMEWASH,
    weight: 2,
  },
];

/// The jungle: timber as the settlement's own, and walls of earth rendered and limewashed.
const TIMBER_AND_RENDER: [Way; 2] = [
  Way {
    build: None,
    walls: OWN,
    weight: 3,
  },
  Way {
    build: Some(WallBuild::MudBrick),
    walls: LIMEWASH,
    weight: 1,
  },
];

/// The ways a settlement built as `settlement` in `climate` picks its houses' walls from.
fn ways_of(settlement: &BuildingStyle, climate: Climate) -> &'static [Way] {
  match (climate, settlement.build) {
    (Climate::Boreal | Climate::Cold, _) => &LOGS,
    (Climate::Arid, _) => &MUD_BRICK,
    (Climate::Tropic, _) => &TIMBER_AND_RENDER,
    (Climate::Temperate, WallBuild::Timber) => &TIMBER_UNDER_THATCH,
    (Climate::Temperate, _) if settlement.cover == Surface::Tile => &STONE_UNDER_TILE,
    // A temperate settlement under thatch or another covering that is not timber keeps
    // its stone or frame, and limewashes its frames.
    (Climate::Temperate, _) => &STONE_UNDER_TILE[..2],
  }
}

/// How one house of a settlement built as `settlement` in `climate` is built, on the plot
/// whose seed is `seed`: the settlement's roofing and roof shade, with walls built one of
/// the country's ways, picked by their weights, in one of that way's colours. The same
/// seed always gives the same house.
#[must_use]
pub fn house_way(settlement: &BuildingStyle, climate: Climate, seed: u32) -> BuildingStyle {
  let ways = ways_of(settlement, climate);
  let mut rng = Mulberry32::new(seed);
  let total: u32 = ways.iter().map(|way| way.weight).sum();
  let mut left = whole(rng.next_f64() * f64::from(total));
  let mut chosen = None;

  for way in ways {
    let weight = usize::try_from(way.weight).unwrap_or(usize::MAX);

    if left < weight {
      chosen = Some(way);

      break;
    }

    left -= weight;
  }

  let Some(way) = chosen else {
    return *settlement;
  };
  let colour = whole(rng.next_f64() * real(way.walls.len()));

  BuildingStyle {
    build: way.build.unwrap_or(settlement.build),
    wall: way.walls.get(colour).copied().unwrap_or(settlement.wall),
    ..*settlement
  }
}
