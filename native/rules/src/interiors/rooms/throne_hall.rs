//! The citadel's throne hall. Mirrors `renderer/interiors/rooms/throne-hall.js`.

use crate::interiors::furnishing::Palette;
use crate::interiors::furnishing::furniture::{
  Habits, banner, brazier, person, pillar, rug, sconce, throne,
};
use crate::interiors::room_plan::RoomPlan;
use crate::interiors::wall_spot::{FACING_EAST, FACING_WEST};
use std::f64::consts::PI;

/// Where the pillars of each row stand along z, in meters. Same values as `rows` in
/// `throneHall`.
const ROWS: [f64; 4] = [-6.0, -2.0, 2.0, 6.0];

/// Where the pairs of guards stand along z, in meters. Same values as in `throneHall`.
const GUARDS: [f64; 3] = [-6.0, -1.0, 4.0];

/// The citadel's throne hall: two rows of pillars along a long carpet to a throne.
/// Every figure is the one in `throneHall` in throne-hall.js.
pub fn throne_hall() -> RoomPlan {
  let lord = Palette {
    tunic: Some("#6a2f3f"),
    cloak: Some("#b8973e"),
    hair: Some("#d8d2c0"),
    ..Palette::default()
  };
  let livery = Palette {
    tunic: Some("#6a6f76"),
    hose: Some("#4a4f56"),
    cloak: Some("#6a2f3f"),
    ..Palette::default()
  };
  let post = |trade| Habits {
    trade: Some(trade),
    ..Habits::default()
  };
  let mut items = vec![throne(0.0, -8.6, None), rug(0.0, -0.4, 3.4, 15.0, None)];

  for z in ROWS {
    items.push(pillar(-5.0, z, Some(8.0), Some(0.5)));
    items.push(pillar(5.0, z, Some(8.0), Some(0.5)));
  }

  for (index, z) in ROWS.into_iter().enumerate() {
    items.push(sconce(-11.0, z + 1.8, FACING_EAST, Some(index % 2 == 0)));
    items.push(sconce(11.0, z + 1.8, FACING_WEST, Some(index % 2 == 1)));
  }

  items.push(person(0.0, -8.45, 0.0, lord, Some(1.0), post("lord")));

  for z in GUARDS {
    for side in [-1.0, 1.0] {
      items.push(person(
        side * 2.6,
        z,
        -side * PI / 2.0,
        livery,
        None,
        post("guard"),
      ));
    }
  }

  items.extend([
    brazier(-2.6, -8.4),
    brazier(2.6, -8.4),
    banner(-6.0, -9.9, None),
    banner(6.0, -9.9, None),
    banner(-2.4, -9.9, Some("#b8973e")),
    banner(2.4, -9.9, Some("#b8973e")),
  ]);

  RoomPlan {
    title: "throne hall",
    outdoor: false,
    w: 22.0,
    d: 20.0,
    h: 8.0,
    wall: "#c3bdb0",
    floor: "#7b766d",
    planks: false,
    bare: false,
    cold: false,
    livestock: false,
    items,
  }
}
