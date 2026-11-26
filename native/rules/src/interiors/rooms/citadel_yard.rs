//! The citadel's great court. Mirrors `renderer/interiors/rooms/citadel-yard.js`.

use crate::interiors::furnishing::Palette;
use crate::interiors::furnishing::furniture::{Habits, person};
use crate::interiors::furnishing::yard::{
  BuildingLook, building, fountain, hedge, lamp, paving, seat, stall, statue, tree,
};
use crate::interiors::place_key::PlaceKind;
use crate::interiors::room_plan::RoomPlan;
use std::f64::consts::PI;

/// The citadel's stone. Same value as `pale` in `citadelYard`.
const PALE: &str = "#c3bdb0";

/// The citadel's colour: its roofs and its guards' cloaks. Same value as `roof`.
const ROOF: &str = "#6a2f3f";

/// Colour of the court's paving. Same value as in `citadelYard`.
const PAVING: &str = "#c9c1ab";

/// The citadel's great court: the throne hall at its head, a chapel, barracks and the
/// houses of the household around a fountain, with an avenue of trees leading up from
/// the gate between hedged gardens, and guards at the gate and the hall door. Every
/// figure is the one in `citadelYard` in citadel-yard.js.
pub fn citadel_yard() -> RoomPlan {
  let livery = Palette {
    tunic: Some("#6a6f76"),
    hose: Some("#4a4f56"),
    cloak: Some(ROOF),
    ..Palette::default()
  };
  let guard = Habits {
    trade: Some("guard"),
    ..Habits::default()
  };
  let look = |to, label, wall, roof| BuildingLook {
    to: Some(to),
    label: Some(label),
    wall: Some(wall),
    roof: Some(roof),
    ..BuildingLook::default()
  };
  let barracks = look(PlaceKind::Barracks, "barracks", PALE, ROOF);
  let house = look(PlaceKind::Cottage, "house", "#d8cdb4", ROOF);
  let mut items = vec![
    paving(0.0, 14.0, 12.0, 82.0, Some(PAVING)),
    paving(0.0, -6.0, 110.0, 9.0, Some(PAVING)),
    fountain(0.0, -6.0),
    building(
      0.0,
      -40.0,
      38.0,
      20.0,
      12.0,
      look(PlaceKind::ThroneHall, "throne hall", PALE, ROOF),
    ),
    building(
      -44.0,
      -38.0,
      16.0,
      16.0,
      9.0,
      look(PlaceKind::Sanctum, "chapel", "#d9d6cc", "#4f5d7a"),
    ),
    building(
      44.0,
      -38.0,
      20.0,
      12.0,
      6.0,
      look(PlaceKind::GreatHall, "guard hall", PALE, ROOF),
    ),
    building(-48.0, 8.0, 14.0, 22.0, 5.5, barracks),
    building(48.0, 8.0, 14.0, 22.0, 5.5, barracks),
  ];

  for x in [-28.0, 28.0] {
    for z in [22.0, 38.0] {
      items.push(building(x, z, 10.0, 8.0, 4.0, house));
    }
  }

  items.extend([
    stall(-14.0, 2.0, Some(ROOF)),
    stall(14.0, 2.0, Some("#3f6f8a")),
    tree(-18.0, -22.0, Some(8.0), None),
    tree(18.0, -22.0, Some(8.0), None),
    tree(-18.0, 46.0, Some(7.0), None),
    tree(18.0, 46.0, Some(7.0), None),
  ]);

  // An avenue of trees and lamps up to the fountain, with gardens laid out to either
  // side of it.
  for z in [18.0, 30.0, 42.0] {
    items.push(tree(-10.0, z, Some(6.5), Some(z * 0.01)));
    items.push(tree(10.0, z, Some(6.5), Some(z * 0.02)));
  }

  for z in [12.0, 24.0, 36.0, 48.0] {
    items.push(lamp(-7.2, z));
    items.push(lamp(7.2, z));
  }

  for side in [-1.0, 1.0] {
    items.extend([
      hedge(side * 25.0, 4.0, 14.0, 1.2),
      hedge(side * 25.0, 14.0, 14.0, 1.2),
      hedge(side * 32.6, 9.0, 1.2, 11.2),
      statue(side * 25.0, 9.0),
      seat(side * 20.5, 9.0, Some(true)),
      seat(side * 29.5, 9.0, Some(true)),
      seat(side * 9.0, -11.8, None),
      lamp(side * 30.0, -11.5),
      lamp(side * 50.0, -11.5),
    ]);
  }

  items.extend([
    person(-5.4, 50.0, PI, livery, None, guard),
    person(5.4, 50.0, PI, livery, None, guard),
    person(-3.0, -29.0, 0.0, livery, None, guard),
    person(3.0, -29.0, 0.0, livery, None, guard),
  ]);

  RoomPlan {
    title: "great court",
    outdoor: true,
    w: 130.0,
    d: 110.0,
    h: 10.0,
    wall: PALE,
    floor: "#86955f",
    planks: false,
    bare: false,
    cold: false,
    livestock: false,
    items,
  }
}
