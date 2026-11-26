//! A walled town.

use rules::interiors::climate::Climate;

use crate::building::{BuildingKind, BuildingStyle};
use crate::prop::PropSpecies;
use crate::yard::YardItem;

use super::curtain_wall::CurtainWall;
use super::site::Site;
use super::site_builder::SiteBuilder;
use super::site_kind::SiteKind;

/// Size of a town over its wall, in metres. Same values as `w` and `d` of
/// `renderer/interiors/rooms/town.js`: 116 by 96, twelve tiles by ten. A small walled
/// market town of two dozen houses.
const SIZE: (f64, f64) = (116.0, 96.0);

/// Height and thickness of the town wall, in metres. Same values as the town's `h` in
/// town.js and `YARD_WALL_THICK` in `renderer/interiors/yard-sizes.js`.
pub(super) const WALL: (f64, f64) = (5.0, 1.2);

/// Where the columns and rows of houses stand, in metres. Same values as in town.js,
/// but for the last row, which there stood at -8, across the cross street; here it
/// stands clear of it at -14.
const HOUSE_COLUMNS: [f64; 6] = [-46.0, -32.0, -18.0, 18.0, 32.0, 46.0];

/// See [`HOUSE_COLUMNS`].
const HOUSE_ROWS: [f64; 3] = [30.0, 12.0, -14.0];

/// The share of house plots that are built on. Same value as in town.js.
const BUILT: f64 = 0.84;

/// Where the market stalls may stand, in metres. Same values as in town.js.
const STALLS: [(f64, f64); 5] = [
  (-8.0, 4.0),
  (8.0, 4.0),
  (-8.0, -8.0),
  (8.0, -8.0),
  (-10.0, -2.0),
];

/// Colours of the stalls' awnings. Same values as `AWNINGS` in town.js.
const AWNINGS: [[u8; 3]; 5] = [
  [0xb5, 0x48, 0x3a],
  [0x3f, 0x6f, 0x8a],
  [0xc9, 0xa2, 0x4a],
  [0x5a, 0x8a, 0x4a],
  [0x7a, 0x4a, 0x7a],
];

/// Where the street lamps stand, in metres. Same values as in town.js.
const LAMPS: [(f64, f64); 6] = [
  (-14.0, 10.0),
  (14.0, 10.0),
  (-14.0, -14.0),
  (14.0, -14.0),
  (-6.0, 34.0),
  (6.0, 34.0),
];

/// Colour of the streets' setts and of the square's flags. Same values as the default
/// paving in `renderer/interiors/yard/paving.js` and the square in town.js.
const PAVING: ([u8; 3], [u8; 3]) = ([0xa8, 0x9a, 0x78], [0xbd, 0xb3, 0x9a]);

/// Colour of the wall's stone. Same value as `wall` in town.js.
const WALL_STONE: [u8; 3] = [0xa9, 0xa5, 0x9b];

/// How far a gatehouse stands out in front of the wall it is built into, in metres.
pub(super) const GATE_PROUD: f64 = 2.0;

/// Where the gate is along the front of a gatehouse, in metres from its middle. Same
/// value as `GATE_X` of the gatehouse's plan: the gatehouse is moved the other way so
/// the gate is on the settlement's middle line.
pub(super) const GATE_OFFSET: f64 = 1.0;

impl SiteBuilder {
  /// Walls a settlement in: the curtain wall with a gap for a gatehouse, the gatehouse
  /// in the gap with its gate on the middle line, and a round tower on each corner with
  /// its door toward the middle.
  pub(super) fn defences(
    &mut self,
    height: f64,
    thickness: f64,
    stone: [u8; 3],
    style: &BuildingStyle,
  ) {
    let (half_width, half_depth) = (self.site.width / 2.0, self.site.depth / 2.0);
    let gatehouse = self.plan(BuildingKind::Gatehouse, style);
    let (gate_width, gate_depth) = match &gatehouse {
      super::site::SiteThing::Building(plan) => {
        let (half_x, half_z) = plan.footprint.half_extent();

        (half_x * 2.0, half_z * 2.0)
      }
      _ => (0.0, 0.0),
    };

    self.wall(CurtainWall {
      half_width,
      half_depth,
      height,
      thickness,
      gap: (
        -GATE_OFFSET - gate_width / 2.0 + thickness / 4.0,
        -GATE_OFFSET + gate_width / 2.0 - thickness / 4.0,
      ),
      toothed: true,
      stone,
    });
    self.fixed(
      gatehouse,
      -GATE_OFFSET,
      half_depth - gate_depth / 2.0 + GATE_PROUD,
      0.0,
    );

    for (east, south) in [(1.0_f64, 1.0_f64), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
      let tower = self.plan(BuildingKind::WallTower, style);
      // The tower's door looks along the diagonal to the middle of the place.
      let turn = (-east).atan2(-south);

      self.fixed(tower, east * half_width, south * half_depth, turn);
    }
  }
}

impl Site {
  /// A walled town, varied by `seed` and built the way `climate` builds: a main street
  /// from the gatehouse to a paved square with a fountain or a well and market stalls,
  /// the common hall, a chapel and an inn along the north side, rows of houses, street
  /// lamps, carts and trees, inside a wall with a tower on each corner.
  #[must_use]
  pub fn town(seed: u32, climate: Climate) -> Self {
    let mut builder = SiteBuilder::new(SiteKind::Town, SIZE.0, SIZE.1, seed);
    let style = BuildingStyle::of_climate(climate, seed);
    let leafy = climate != Climate::Arid;
    let flip = if builder.roll() < 0.5 { -1.0 } else { 1.0 };
    let paving = |width: f64, depth: f64, color: [u8; 3]| YardItem::Paving {
      width,
      depth,
      color,
    };

    builder.defences(WALL.0, WALL.1, WALL_STONE, &BuildingStyle::CASTLE);
    builder.yard(paving(9.0, 72.0, PAVING.0), 0.0, 12.0, 0.0);
    builder.yard(paving(100.0, 7.0, PAVING.0), 0.0, -2.0, 0.0);
    builder.yard(paving(26.0, 22.0, PAVING.1), 0.0, -2.0, 0.0);

    let middle = if builder.roll() < 0.6 {
      YardItem::Fountain
    } else {
      YardItem::Well
    };

    builder.yard(middle, 0.0, -2.0, 0.0);
    builder.building(BuildingKind::CommonHall, &style, 0.0, -34.0, 0.0);
    builder.building(
      BuildingKind::Chapel,
      &BuildingStyle::CASTLE,
      -32.0 * flip,
      -33.0,
      0.0,
    );
    builder.building(BuildingKind::Inn, &style, 32.0 * flip, -34.0, 0.0);
    builder.building(BuildingKind::Shop, &style, 18.0 * flip, -30.0, 0.0);

    for x in HOUSE_COLUMNS {
      for z in HOUSE_ROWS {
        let wanted = builder.roll() < BUILT;
        let (x, z) = (x + builder.wander(2.0), z + builder.wander(2.0));

        if wanted {
          let house_style = BuildingStyle::of_climate(climate, builder.building_seed());

          builder.building(
            BuildingKind::TownHouse,
            &BuildingStyle {
              build: style.build,
              cover: style.cover,
              flat: style.flat,
              ..house_style
            },
            x,
            z,
            0.0,
          );
        } else if leafy {
          builder.tree(PropSpecies::BroadleafB, x, z);
        }
      }
    }

    let stalls = 2 + crate::number::whole(builder.roll() * 4.0);

    for &(x, z) in STALLS.iter().take(stalls) {
      let awning = builder.pick(&AWNINGS, AWNINGS[0]);

      builder.yard(YardItem::Stall { awning }, x, z, 0.0);
    }

    for (x, z) in [(11.0 * flip, -3.0), (-20.0 * flip, 28.0)] {
      let turn = builder.roll() * 6.0;

      builder.yard(YardItem::Cart, x, z, turn);
    }

    for (x, z) in LAMPS {
      builder.yard(YardItem::Lamp, x, z, 0.0);
    }

    builder.yard(YardItem::Well, -24.0 * flip, 21.0, 0.0);

    if leafy {
      let trees = 3 + crate::number::whole(builder.roll() * 5.0);

      for _ in 0..trees {
        let side = if builder.roll() < 0.5 { -1.0 } else { 1.0 };
        let (x, z) = (
          side * (8.0 + builder.roll() * 4.0),
          16.0 + builder.roll() * 22.0,
        );

        builder.tree(PropSpecies::BroadleafB, x, z);
      }

      builder.tree(PropSpecies::BroadleafA, -52.0, -20.0);
      builder.tree(PropSpecies::BroadleafA, 52.0, -18.0);
    }

    builder.finish()
  }
}
