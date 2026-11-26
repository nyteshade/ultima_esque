//! Drawing up the plan of any kind of building.

use world::rng::hash_ints;

use crate::number::hashable;

use super::super::building_kind::BuildingKind;
use super::super::building_plan::BuildingPlan;
use super::super::building_style::BuildingStyle;
use super::super::furnish::furnish;
use super::cottage::cottage;
use super::gatehouse::gatehouse;
use super::hall::{BARRACKS, CHAPEL, COMMON_HALL, GREAT_HALL, SHED, STABLE, THRONE_HALL, hall};
use super::inn::inn;
use super::keep_tower::keep_tower;
use super::lighthouse::lighthouse;
use super::shop::shop;
use super::town_house::town_house;
use super::wall_tower::wall_tower;
use super::windmill::windmill;

/// Mixed into a building's seed for the choices made in furnishing it, so they do not
/// follow the choices made in drawing up its walls. Any fixed number serves.
const FURNISH_SALT: i32 = 9_151;

impl BuildingPlan {
  /// The plan of a building of `kind`, built the way `style` builds, furnished. `seed`
  /// varies what varies from one building of a kind to the next: a cottage's size and
  /// which end its hearth is at, what stands where inside. The same seed and style
  /// always give the same plan.
  #[must_use]
  pub fn of(kind: BuildingKind, seed: u32, style: &BuildingStyle) -> Self {
    let bare = match kind {
      BuildingKind::Cottage => cottage(seed, style),
      BuildingKind::TownHouse => town_house(seed, style),
      BuildingKind::Inn => inn(style),
      BuildingKind::CommonHall => hall(&COMMON_HALL, style),
      BuildingKind::Barracks => hall(&BARRACKS, style),
      BuildingKind::Shop => shop(style),
      BuildingKind::Chapel => hall(&CHAPEL, style),
      BuildingKind::GreatHall => hall(&GREAT_HALL, style),
      BuildingKind::ThroneHall => hall(&THRONE_HALL, style),
      BuildingKind::Stable => hall(&STABLE, style),
      BuildingKind::Shed => hall(&SHED, style),
      BuildingKind::KeepTower => keep_tower(style),
      BuildingKind::WallTower => wall_tower(seed.is_multiple_of(2), style),
      BuildingKind::Gatehouse => gatehouse(style),
      BuildingKind::Windmill => windmill(style),
      BuildingKind::Lighthouse => lighthouse(style),
    };

    furnish(bare, hash_ints(&[hashable(seed), FURNISH_SALT]))
  }

  /// The style a kind of building is shown in when none is asked for: the village's for
  /// a cottage, the castle's for a keep, and so on.
  #[must_use]
  pub fn usual_style(kind: BuildingKind) -> BuildingStyle {
    match kind {
      BuildingKind::Cottage => BuildingStyle::VILLAGE,
      BuildingKind::Stable | BuildingKind::Shed => BuildingStyle::BOARDED,
      BuildingKind::Barracks
      | BuildingKind::GreatHall
      | BuildingKind::KeepTower
      | BuildingKind::WallTower
      | BuildingKind::Gatehouse => BuildingStyle::CASTLE,
      BuildingKind::ThroneHall => BuildingStyle::CITADEL,
      BuildingKind::Windmill => BuildingStyle::MILL,
      BuildingKind::Lighthouse => BuildingStyle::LIGHTHOUSE,
      BuildingKind::TownHouse
      | BuildingKind::Inn
      | BuildingKind::CommonHall
      | BuildingKind::Shop
      | BuildingKind::Chapel => BuildingStyle::TOWN,
    }
  }
}
