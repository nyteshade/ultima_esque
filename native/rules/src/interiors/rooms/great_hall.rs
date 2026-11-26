//! A keep's great hall. Mirrors `renderer/interiors/rooms/great-hall.js`.

use crate::interiors::furnishing::Palette;
use crate::interiors::furnishing::furniture::{
  Habits, banner, bench, brazier, candle, person, pillar, rug, sconce, table, throne,
};
use crate::interiors::room_plan::RoomPlan;
use crate::interiors::wall_spot::{FACING_EAST, FACING_WEST};

/// The keep's colour: its banners, rug, throne and its guards' cloaks. Same value as in
/// `greatHall`.
const BLUE: &str = "#2f4f6a";

/// Where the two rows of pillars stand along x, and the pillars of each along z, in
/// meters. Same values as in `greatHall`.
const PILLAR_ROWS: [f64; 2] = [-5.5, 5.5];
/// See [`PILLAR_ROWS`].
const PILLARS: [f64; 3] = [-3.5, 0.5, 4.0];

/// Where the torches hang along the side walls, in meters. Same values as in
/// `greatHall`.
const TORCHES: [f64; 3] = [-4.4, 0.4, 4.9];

/// A keep's great hall: a pillared room with a high table and a lord's seat. Every
/// figure is the one in `greatHall` in great-hall.js.
pub fn great_hall() -> RoomPlan {
  let lord = Palette {
    tunic: Some(BLUE),
    cloak: Some("#b8973e"),
    hair: Some("#4a3324"),
    ..Palette::default()
  };
  let livery = Palette {
    tunic: Some("#6a6f76"),
    hose: Some("#4a4f56"),
    cloak: Some(BLUE),
    ..Palette::default()
  };
  let post = |trade| Habits {
    trade: Some(trade),
    ..Habits::default()
  };
  let mut items = vec![
    throne(0.0, -5.3, Some(BLUE)),
    rug(0.0, -0.5, 3.0, 9.0, Some(BLUE)),
  ];

  for x in PILLAR_ROWS {
    items.extend(PILLARS.map(|z| pillar(x, z, Some(6.0), None)));
  }

  items.extend([
    table(-2.9, -1.5, Some(1.2), Some(4.5)),
    bench(-3.9, -1.5, Some(0.5)),
    table(2.9, -1.5, Some(1.2), Some(4.5)),
    bench(3.9, -1.5, Some(0.5)),
    candle(-2.9, -2.6, None),
    candle(-2.9, -0.4, None),
    candle(2.9, -2.6, None),
    candle(2.9, -0.4, None),
    person(0.0, -5.15, 0.0, lord, Some(1.0), post("lord")),
    person(-1.9, 4.6, 0.0, livery, None, post("guard")),
    person(1.9, 4.6, 0.0, livery, None, post("guard")),
    brazier(-1.8, -5.6),
    brazier(1.8, -5.6),
  ]);

  // Of each pair of torches only one casts light: the middle one on the far wall.
  for (index, z) in TORCHES.into_iter().enumerate() {
    items.push(sconce(-9.0, z, FACING_EAST, Some(index != 1)));
    items.push(sconce(9.0, z, FACING_WEST, Some(index == 1)));
  }

  items.extend([
    banner(-3.5, -6.4, Some(BLUE)),
    banner(3.5, -6.4, Some(BLUE)),
  ]);

  RoomPlan {
    title: "great hall",
    outdoor: false,
    w: 18.0,
    d: 13.0,
    h: 6.0,
    wall: "#a9a59b",
    floor: "#6f6a62",
    planks: false,
    bare: false,
    cold: false,
    livestock: false,
    items,
  }
}
