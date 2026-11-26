//! A town's common hall. Mirrors `renderer/interiors/rooms/hall.js`.

use crate::interiors::furnishing::Palette;
use crate::interiors::furnishing::furniture::{
  Habits, barrel, bench, candle, crate_of, hearth, person, rug, sconce, shelves, stool, table,
};
use crate::interiors::room_plan::RoomPlan;
use crate::interiors::wall_spot::{FACING_EAST, FACING_SOUTH, FACING_WEST};

/// A town's common hall: long tables, a hearth and a corner of stores. Every figure is
/// the one in `hall` in hall.js: places and sizes in meters, turns in radians.
pub fn hall() -> RoomPlan {
  let elder = Palette {
    tunic: Some("#7a4a3a"),
    cloak: Some("#d8c9a3"),
    hair: Some("#8a8a8a"),
    ..Palette::default()
  };
  let forester = Palette {
    tunic: Some("#4a6a4a"),
    hose: Some("#3a2a1e"),
    cloak: Some("#4a6a4a"),
    ..Palette::default()
  };

  RoomPlan {
    title: "common hall",
    outdoor: false,
    w: 14.0,
    d: 10.0,
    h: 4.6,
    wall: "#cdbf9f",
    floor: "#8a6f4c",
    planks: true,
    bare: false,
    cold: false,
    livestock: false,
    items: vec![
      hearth(0.0, -4.4, None),
      rug(0.0, -1.6, 4.0, 2.6, None),
      table(-3.8, -0.5, None, None),
      bench(-3.8, -1.4, None),
      bench(-3.8, 0.4, None),
      table(3.8, -0.5, None, None),
      bench(3.8, -1.4, None),
      bench(3.8, 0.4, None),
      barrel(-6.2, -4.2),
      barrel(-5.3, -4.3),
      barrel(-6.2, -3.3),
      crate_of(6.1, -4.2, None),
      crate_of(5.9, -3.2, Some(0.6)),
      candle(-3.8, -0.5, None),
      candle(3.8, -0.5, None),
      shelves(6.99, 0.5, FACING_WEST),
      stool(-1.8, -3.2),
      stool(1.9, -3.1),
      person(1.2, -3.4, 0.4, elder, None, Habits::default()),
      person(-5.2, -0.5, 1.6, forester, None, Habits::default()),
      sconce(-4.5, -5.0, FACING_SOUTH, None),
      sconce(4.5, -5.0, FACING_SOUTH, None),
      sconce(-7.0, 3.3, FACING_EAST, Some(false)),
      sconce(7.0, 3.3, FACING_WEST, Some(false)),
    ],
  }
}
