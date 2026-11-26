//! The plan of a planned place.

use super::barracks::barracks;
use super::citadel_yard::citadel_yard;
use super::cottage::cottage;
use super::great_hall::great_hall;
use super::hall::hall;
use super::inn::inn;
use super::keep_yard::keep_yard;
use super::sanctum::sanctum;
use super::throne_hall::throne_hall;
use super::town::town;
use super::village_green::village_green;
use crate::interiors::climate::Climate;
use crate::interiors::place_key::PlaceKind;
use crate::interiors::room_plan::RoomPlan;

/// The plan of a kind of planned place, laid out by a seed and built for a climate
/// (`None` where the place's key names none, which builds for temperate country).
/// Mirrors the table `PLANS` in `renderer/interiors/plans.js`: only some kinds differ by
/// seed, and only towns and villages by climate.
pub fn plan_for(kind: PlaceKind, seed: u32, climate: Option<Climate>) -> RoomPlan {
  match kind {
    PlaceKind::Town => town(seed, climate),
    PlaceKind::Village => village_green(seed, climate),
    PlaceKind::Keep => keep_yard(),
    PlaceKind::Citadel => citadel_yard(),
    PlaceKind::Hall => hall(),
    PlaceKind::Inn => inn(seed),
    PlaceKind::Barracks => barracks(seed),
    PlaceKind::Cottage => cottage(seed),
    PlaceKind::Sanctum => sanctum(),
    PlaceKind::GreatHall => great_hall(),
    PlaceKind::ThroneHall => throne_hall(),
  }
}
