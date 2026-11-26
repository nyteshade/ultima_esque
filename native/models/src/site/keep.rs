//! A keep: its tower and hall in a walled bailey.

use std::f64::consts::FRAC_PI_2;

use crate::building::{BuildingKind, BuildingStyle};
use crate::prop::PropSpecies;
use crate::yard::YardItem;

use super::site::Site;
use super::site_builder::SiteBuilder;
use super::site_kind::SiteKind;

/// Size of a keep's bailey over its wall, in metres. Same values as `w` and `d` of
/// `renderer/interiors/rooms/keep-yard.js`: 66 by 58, seven tiles by six. (On the map
/// the browser version drew the whole keep 6.8 m square.)
const SIZE: (f64, f64) = (66.0, 58.0);

/// Height and thickness of the curtain wall, in metres. Same height as the bailey's `h`
/// in keep-yard.js; a curtain wall of that height is about 2 m thick.
const WALL: (f64, f64) = (8.0, 2.0);

/// Colour of the wall's stone and the paving. Same values as in keep-yard.js and the
/// default paving of `renderer/interiors/yard/paving.js`.
const STONE: ([u8; 3], [u8; 3]) = ([0xa9, 0xa5, 0x9b], [0xa8, 0x9a, 0x78]);

impl Site {
  /// A keep, varied by `seed` in its furnishing: the great hall across the north of the
  /// bailey with the keep's tower beside it, barracks to the west, stables and the
  /// steward's house to the east, a paved way from the gatehouse, a well, lamps, hay
  /// and a tree, inside a curtain wall with a tower on each corner.
  #[must_use]
  pub fn keep(seed: u32) -> Self {
    let mut builder = SiteBuilder::new(SiteKind::Keep, SIZE.0, SIZE.1, seed);
    let castle = BuildingStyle::CASTLE;

    builder.defences(WALL.0, WALL.1, STONE.0, &castle);
    builder.yard(
      YardItem::Paving {
        width: 7.0,
        depth: 36.0,
        color: STONE.1,
      },
      0.0,
      9.0,
      0.0,
    );
    builder.building(BuildingKind::GreatHall, &castle, 5.0, -18.0, 0.0);
    builder.building(BuildingKind::KeepTower, &castle, -19.5, -17.0, 0.0);
    builder.building(BuildingKind::Barracks, &castle, -21.0, 9.0, FRAC_PI_2);
    builder.building(
      BuildingKind::Stable,
      &BuildingStyle::BOARDED,
      22.0,
      16.0,
      -FRAC_PI_2,
    );
    builder.building(BuildingKind::Cottage, &castle, 23.0, 1.5, -FRAC_PI_2);
    builder.yard(YardItem::Well, -10.0, 20.0, 0.0);

    for (x, z) in [(-5.0, 20.0), (5.0, 20.0), (-5.0, -2.0), (5.0, -2.0)] {
      builder.yard(YardItem::Lamp, x, z, 0.0);
    }

    builder.tree(PropSpecies::HaystackA, 10.0, 24.0);
    builder.tree(PropSpecies::BroadleafA, 11.0, 6.0);
    builder.finish()
  }
}
