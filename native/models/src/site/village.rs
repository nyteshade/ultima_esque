//! A village: cottages round a green.

use std::f64::consts::{FRAC_PI_2, PI};

use rules::interiors::climate::Climate;

use crate::building::{BuildingKind, BuildingStyle};
use crate::prop::PropSpecies;
use crate::yard::YardItem;

use super::curtain_wall::CurtainWall;
use super::site::Site;
use super::site_builder::SiteBuilder;
use super::site_kind::SiteKind;

/// Size of a village over its wall, in metres. Same values as `w` and `d` of
/// `renderer/interiors/rooms/village-green.js`: 70 by 60, seven tiles by six.
const SIZE: (f64, f64) = (70.0, 60.0);

/// Where the cottages stand, as (x, z) in metres. Same plots as in village-green.js.
const PLOTS: [(f64, f64); 7] = [
  (-22.0, 12.0),
  (22.0, 12.0),
  (-24.0, -10.0),
  (24.0, -10.0),
  (-8.0, -22.0),
  (10.0, -22.0),
  (0.0, 20.0),
];

/// The share of plots that are built on, and the most cottages a village has. Same
/// values as in village-green.js.
const BUILT: (f64, usize) = (0.8, 6);

/// Height and thickness of the dry-stone wall round a village, in metres. The browser
/// version's was 2 m high; a field wall is chest high, 1.2 m, and two feet thick.
const WALL: (f64, f64) = (1.2, 0.6);

/// Width of the gateway, in metres: a cart and a walker beside it. (The browser
/// version's gateway, `GATE_WIDTH`, was 7 m.)
const GATEWAY: f64 = 4.0;

/// Colour of the path and of the wall's stone. Same values as in village-green.js.
const PATH: [u8; 3] = [0xa8, 0x9a, 0x78];

/// Colour of the wall. Same value as `wall` in village-green.js.
const WALL_STONE: [u8; 3] = [0x8e, 0x8a, 0x7c];

impl Site {
  /// A village, varied by `seed` and built the way `climate` builds: up to six cottages
  /// facing a green with a well on it, a path from the gateway, vegetable plots,
  /// washing lines, woodpiles, a cart, haystacks, fences and trees, inside a low wall.
  #[must_use]
  pub fn village(seed: u32, climate: Climate) -> Self {
    let mut builder = SiteBuilder::new(SiteKind::Village, SIZE.0, SIZE.1, seed);
    let style = if climate == Climate::Temperate {
      BuildingStyle::VILLAGE
    } else {
      BuildingStyle::of_climate(climate, seed)
    };
    let leafy = climate != Climate::Arid;
    let mut built = 0;

    builder.wall(CurtainWall {
      half_width: SIZE.0 / 2.0,
      half_depth: SIZE.1 / 2.0,
      height: WALL.0,
      thickness: WALL.1,
      gap: (-GATEWAY / 2.0, GATEWAY / 2.0),
      toothed: false,
      stone: WALL_STONE,
    });
    builder.yard(
      YardItem::Paving {
        width: 5.0,
        depth: 30.0,
        color: PATH,
      },
      0.0,
      14.0,
      0.0,
    );

    let well = (builder.wander(4.0), -2.0 + builder.wander(2.0));

    builder.yard(YardItem::Well, well.0, well.1, 0.0);

    for (x, z) in PLOTS {
      let wanted = builder.roll() < BUILT.0;
      let (x, z) = (x + builder.wander(2.0), z + builder.wander(1.5));
      // Every cottage faces the green: the ones along the sides across it, the ones at
      // the ends along it.
      let turn = if x < -15.0 {
        FRAC_PI_2
      } else if x > 15.0 {
        -FRAC_PI_2
      } else if z > 0.0 {
        PI
      } else {
        0.0
      };

      if wanted && built < BUILT.1 && builder.building(BuildingKind::Cottage, &style, x, z, turn) {
        built += 1;
      }
    }

    builder.yard(
      YardItem::Plot {
        width: 7.0,
        depth: 5.0,
      },
      -26.0,
      -22.0,
      0.0,
    );
    builder.yard(
      YardItem::Plot {
        width: 6.0,
        depth: 6.0,
      },
      27.0,
      23.0,
      0.0,
    );
    builder.yard(YardItem::Washing { length: 5.0 }, -12.0, -8.0, 0.0);
    builder.yard(YardItem::Washing { length: 4.0 }, 12.0, 6.0, 0.0);
    builder.yard(YardItem::Woodpile, -30.0, 2.0, FRAC_PI_2);
    builder.yard(YardItem::Woodpile, 31.0, 0.0, FRAC_PI_2);

    let cart_turn = builder.roll() * 6.0;

    builder.yard(YardItem::Cart, 9.0, 12.0, cart_turn);

    for (x, z) in [(-30.0, 24.0), (-25.0, 25.5), (30.0, -24.0)] {
      builder.tree(PropSpecies::HaystackA, x, z);
    }

    builder.yard(YardItem::Fence { length: 12.0 }, -14.0, 27.5, 0.0);
    builder.yard(YardItem::Fence { length: 12.0 }, 16.0, 27.5, 0.0);

    if leafy {
      let trees = 2 + crate::number::whole(builder.roll() * 4.0);

      for _ in 0..trees {
        let (x, z) = (builder.wander(12.0), builder.wander(6.0));

        builder.tree(PropSpecies::BroadleafA, x, z);
      }

      builder.tree(PropSpecies::BroadleafB, 30.0, 24.0);
    }

    builder.finish()
  }
}
