//! A barracks. Mirrors `renderer/interiors/rooms/barracks.js`.

use crate::interiors::furnishing::furniture::{
  Habits, bed, bench, brazier, candle, crate_of, person, rack, sconce, table,
};
use crate::interiors::furnishing::{Item, Palette};
use crate::interiors::room_plan::RoomPlan;
use crate::interiors::wall_spot::FACING_SOUTH;
use std::f64::consts::PI;
use world::rng::Mulberry32;

/// The colours the garrison's cloaks come in: one or the other for the whole barracks.
/// Same values as in `barracks`.
const CLOAKS: (&str, &str) = ("#2f4f6a", "#6a2f3f");

/// Colour of the cots' blankets. Same value as in `barracks`.
const BLANKET: &str = "#5a5f66";

/// The share of barracks with a second guard off watch. Same value as in `barracks`.
const SECOND_GUARD: f64 = 0.6;

/// Where the two rows of cots stand along x, and the cots of each row along z, in
/// meters. Same values as in `barracks`.
const ROWS: [f64; 2] = [-5.6, 5.6];
/// See [`ROWS`].
const COTS: [f64; 3] = [-2.6, 0.0, 2.6];

/// A barracks: two rows of cots with a chest at the foot of each, spears racked on the
/// end wall, and a table where whoever is off watch sits.
pub fn barracks(seed: u32) -> RoomPlan {
  let mut rng = Mulberry32::new(seed);
  let livery = Palette {
    tunic: Some("#6a6f76"),
    hose: Some("#4a4f56"),
    cloak: Some(if rng.next_f64() < 0.5 {
      CLOAKS.0
    } else {
      CLOAKS.1
    }),
    ..Palette::default()
  };
  let guard = |bed: (f64, f64)| Habits {
    trade: Some("guard"),
    bed: Some(bed),
    ..Habits::default()
  };
  let mut items: Vec<Item> = Vec::new();

  for x in ROWS {
    for z in COTS {
      items.push(bed(x, z, Some(BLANKET)));
      items.push(crate_of(
        x + if x < 0.0 { 1.5 } else { -1.5 },
        z + 0.9,
        Some(0.55),
      ));
    }
  }

  items.extend([
    rack(-2.2, -4.99),
    rack(2.2, -4.99),
    brazier(0.0, -3.4),
    table(0.0, 0.6, Some(2.4), Some(1.1)),
    bench(0.0, -0.3, Some(2.2)),
    bench(0.0, 1.5, Some(2.2)),
    candle(0.0, 0.6, None),
    // The day watch, off duty. At night they are in their cots.
    person(1.9, 2.2, PI, livery, None, guard((-5.6, 0.0))),
  ]);

  if rng.next_f64() < SECOND_GUARD {
    items.push(person(-0.6, -1.1, 0.2, livery, None, guard((5.6, -2.6))));
  }

  items.extend([
    sconce(-5.0, -5.0, FACING_SOUTH, None),
    sconce(5.0, -5.0, FACING_SOUTH, None),
  ]);

  RoomPlan {
    title: "barracks",
    outdoor: false,
    w: 15.0,
    d: 10.0,
    h: 4.2,
    wall: "#b3aea2",
    floor: "#6f6557",
    planks: false,
    bare: false,
    cold: false,
    livestock: false,
    items,
  }
}
