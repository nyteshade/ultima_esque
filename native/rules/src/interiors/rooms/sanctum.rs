//! A shrine's sanctum. Mirrors `renderer/interiors/rooms/sanctum.js`.

use crate::interiors::furnishing::Palette;
use crate::interiors::furnishing::furniture::{Habits, altar, candle, person, pillar, rug, sconce};
use crate::interiors::room_plan::RoomPlan;
use crate::interiors::wall_spot::{FACING_EAST, FACING_SOUTH, FACING_WEST};
use std::f64::consts::PI;
use world::js_number::{cos, sin};

/// Pillars in the ring round the altar. Same value as in `sanctum`.
const PILLARS: u32 = 6;

/// The ring's radius, in meters. Same value as in `sanctum`.
const RING: f64 = 3.6;

/// Where the altar, and the middle of the ring, stands along z, in meters. Same value
/// as in `sanctum`.
const ALTAR_Z: f64 = -0.6;

/// A shrine's sanctum: an altar with a glowing crystal inside a ring of pillars. The
/// first pillar is due east of the altar, so that the ring opens toward the door. Every
/// other figure is the one in `sanctum` in sanctum.js.
pub fn sanctum() -> RoomPlan {
  let keeper = Palette {
    tunic: Some("#e6dfcf"),
    cloak: Some("#e6dfcf"),
    hose: Some("#8a8378"),
    hair: Some("#8a8a8a"),
    ..Palette::default()
  };
  let keeps_the_shrine = Habits {
    trade: Some("keeper"),
    ..Habits::default()
  };
  let mut items = vec![
    altar(0.0, ALTAR_Z, None),
    rug(0.0, 3.1, 2.2, 3.6, Some("#3f6f7a")),
  ];

  items.extend((0..PILLARS).map(|i| {
    let turn = f64::from(i) / f64::from(PILLARS) * PI * 2.0;

    pillar(
      cos(turn) * RING,
      sin(turn) * RING + ALTAR_Z,
      Some(5.5),
      Some(0.3),
    )
  }));
  items.extend([
    candle(-0.6, ALTAR_Z, Some(1.0)),
    candle(0.6, ALTAR_Z, Some(1.0)),
    person(1.6, 0.6, -0.6, keeper, None, keeps_the_shrine),
    sconce(-3.0, -5.5, FACING_SOUTH, None),
    sconce(3.0, -5.5, FACING_SOUTH, None),
    sconce(-5.5, 2.0, FACING_EAST, Some(false)),
    sconce(5.5, 2.0, FACING_WEST, Some(false)),
  ]);

  RoomPlan {
    title: "sanctum",
    outdoor: false,
    w: 11.0,
    d: 11.0,
    h: 5.5,
    wall: "#d9d6cc",
    floor: "#bdb9ad",
    planks: false,
    bare: false,
    cold: false,
    livestock: false,
    items,
  }
}
