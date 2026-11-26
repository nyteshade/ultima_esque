//! A keep's bailey. Mirrors `renderer/interiors/rooms/keep-yard.js`.

use crate::interiors::furnishing::Palette;
use crate::interiors::furnishing::furniture::{Habits, person};
use crate::interiors::furnishing::yard::{
  BuildingLook, building, haystack, lamp, paving, tree, well,
};
use crate::interiors::place_key::PlaceKind;
use crate::interiors::room_plan::RoomPlan;
use std::f64::consts::PI;

/// The keep's stone. Same value as `stone` in `keepYard`.
const STONE: &str = "#a9a59b";

/// A keep's bailey: the great hall at the back, barracks and stables down the sides.
/// Every figure is the one in `keepYard` in keep-yard.js.
pub fn keep_yard() -> RoomPlan {
  let livery = Palette {
    tunic: Some("#6a6f76"),
    hose: Some("#4a4f56"),
    cloak: Some("#2f4f6a"),
    ..Palette::default()
  };
  let guard = Habits {
    trade: Some("guard"),
    ..Habits::default()
  };
  let great_hall = BuildingLook {
    to: Some(PlaceKind::GreatHall),
    label: Some("great hall"),
    wall: Some("#b3aea2"),
    roof: Some("#4f5d7a"),
    ..BuildingLook::default()
  };
  let barracks = BuildingLook {
    to: Some(PlaceKind::Barracks),
    label: Some("barracks"),
    wall: Some(STONE),
    roof: Some("#5d4630"),
    ..BuildingLook::default()
  };
  let stables = BuildingLook {
    label: Some("stables"),
    wall: Some("#8a6a42"),
    roof: Some("#5d4630"),
    timber: Some(true),
    ..BuildingLook::default()
  };
  let stewards = BuildingLook {
    to: Some(PlaceKind::Cottage),
    label: Some("steward's house"),
    wall: Some(STONE),
    ..BuildingLook::default()
  };

  RoomPlan {
    title: "bailey",
    outdoor: true,
    w: 66.0,
    d: 58.0,
    h: 8.0,
    wall: STONE,
    floor: "#7f8a5c",
    planks: false,
    bare: false,
    cold: false,
    livestock: false,
    items: vec![
      paving(0.0, 6.0, 7.0, 42.0, None),
      building(0.0, -19.0, 26.0, 14.0, 9.0, great_hall),
      building(-23.0, 2.0, 12.0, 16.0, 4.5, barracks),
      building(23.0, 4.0, 12.0, 12.0, 4.0, stables),
      building(23.0, -14.0, 10.0, 9.0, 4.0, stewards),
      well(-10.0, 14.0),
      lamp(-5.0, 20.0),
      lamp(5.0, 20.0),
      lamp(-5.0, -8.0),
      lamp(5.0, -8.0),
      person(-4.4, 26.0, PI, livery, None, guard),
      person(4.4, 26.0, PI, livery, None, guard),
      haystack(24.0, 16.0),
      haystack(27.0, 19.0),
      tree(12.0, 18.0, Some(6.0), None),
    ],
  }
}
