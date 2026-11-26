//! A citadel: a throne hall and its great court.

use std::f64::consts::FRAC_PI_2;

use crate::building::{BuildingKind, BuildingStyle};
use crate::prop::PropSpecies;
use crate::yard::YardItem;

use super::site::Site;
use super::site_builder::SiteBuilder;
use super::site_kind::SiteKind;

/// Size of a citadel's court over its wall, in metres. Same values as `w` and `d` of
/// `renderer/interiors/rooms/citadel-yard.js`: 130 by 110, thirteen tiles by eleven.
/// (On the map the browser version drew the whole citadel 26 by 8 m.)
const SIZE: (f64, f64) = (130.0, 110.0);

/// Height and thickness of the curtain wall, in metres. Same height as the court's `h`
/// in citadel-yard.js; walls of 10 m are about 2.4 m thick.
const WALL: (f64, f64) = (10.0, 2.4);

/// Colour of the pale stone and of the paving. Same values as `pale` and the paving in
/// citadel-yard.js.
const STONE: ([u8; 3], [u8; 3]) = ([0xc3, 0xbd, 0xb0], [0xc9, 0xc1, 0xab]);

/// Colour of a stall's awning in the court. Same value as the second stall's in
/// citadel-yard.js.
const BLUE_AWNING: [u8; 3] = [0x3f, 0x6f, 0x8a];

/// Colour of the citadel's livery, on the other stall. Same value as `roof` in
/// citadel-yard.js.
const LIVERY: [u8; 3] = [0x6a, 0x2f, 0x3f];

impl Site {
  /// A citadel, varied by `seed` in its furnishing: the throne hall across the north of
  /// the great court, a chapel and a guard hall beside it, barracks down both sides,
  /// houses by the gate, a paved way and a cross way meeting at a fountain, hedged
  /// gardens with statues and seats, lamps and avenues of trees, inside high walls with
  /// a tower on each corner.
  #[must_use]
  pub fn citadel(seed: u32) -> Self {
    let mut builder = SiteBuilder::new(SiteKind::Citadel, SIZE.0, SIZE.1, seed);
    let style = BuildingStyle::CITADEL;
    let paving = |width: f64, depth: f64| YardItem::Paving {
      width,
      depth,
      color: STONE.1,
    };

    builder.defences(WALL.0, WALL.1, STONE.0, &style);
    builder.yard(paving(12.0, 78.0), 0.0, 16.0, 0.0);
    builder.yard(paving(110.0, 9.0), 0.0, -6.0, 0.0);
    builder.yard(YardItem::Fountain, 0.0, -6.0, 0.0);
    builder.building(BuildingKind::ThroneHall, &style, 0.0, -38.0, 0.0);
    builder.building(BuildingKind::Chapel, &style, -44.0, -36.0, 0.0);
    builder.building(BuildingKind::GreatHall, &style, 46.0, -36.0, 0.0);

    for side in [-1.0, 1.0] {
      builder.building(
        BuildingKind::Barracks,
        &style,
        side * 50.0,
        14.0,
        -side * FRAC_PI_2,
      );

      for z in [26.0, 42.0] {
        builder.building(
          BuildingKind::TownHouse,
          &style,
          side * 26.0,
          z,
          -side * FRAC_PI_2,
        );
      }

      builder.yard(
        YardItem::Hedge {
          width: 14.0,
          depth: 1.2,
        },
        side * 25.0,
        3.0,
        0.0,
      );
      builder.yard(
        YardItem::Hedge {
          width: 14.0,
          depth: 1.2,
        },
        side * 25.0,
        15.0,
        0.0,
      );
      builder.yard(YardItem::Statue, side * 25.0, 9.0, 0.0);
      builder.yard(
        YardItem::Seat { backed: true },
        side * 20.5,
        9.0,
        side * FRAC_PI_2,
      );
      builder.yard(YardItem::Seat { backed: false }, side * 9.0, -12.5, 0.0);
      builder.yard(YardItem::Lamp, side * 30.0, -12.0, 0.0);
      builder.yard(YardItem::Lamp, side * 50.0, -12.0, 0.0);
      builder.tree(PropSpecies::BroadleafA, side * 20.0, -20.0);

      for z in [12.0, 24.0, 36.0, 48.0] {
        builder.yard(YardItem::Lamp, side * 7.2, z, 0.0);
      }

      for z in [18.0, 30.0, 42.0] {
        builder.tree(PropSpecies::BroadleafB, side * 11.0, z);
      }
    }

    builder.yard(YardItem::Stall { awning: LIVERY }, -14.0, 3.0, 0.0);
    builder.yard(
      YardItem::Stall {
        awning: BLUE_AWNING,
      },
      14.0,
      3.0,
      0.0,
    );
    builder.finish()
  }
}
