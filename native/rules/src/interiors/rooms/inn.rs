//! An inn's taproom. Mirrors `renderer/interiors/rooms/inn.js`.

use crate::interiors::furnishing::furniture::{
  Habits, barrel, bench, candle, counter, hearth, person, rug, sconce, shelves, stool, table,
  tableware,
};
use crate::interiors::furnishing::{Item, Palette};
use crate::interiors::pick::pick;
use crate::interiors::room_plan::RoomPlan;
use crate::interiors::wall_spot::{FACING_EAST, FACING_SOUTH, FACING_WEST};
use std::f64::consts::PI;
use world::rng::Mulberry32;

/// Colours patrons wear. Same values as `COATS` in inn.js.
const COATS: [&str; 6] = [
  "#7a4a3a", "#4a6a4a", "#5a4a7a", "#3f5f7a", "#8a7a4a", "#6a6a6a",
];

/// What patrons wear on their heads; the empty ones go bareheaded. Same values as in
/// `inn`.
const HATS: [&str; 4] = ["cap", "hood", "", ""];

/// Where the patrons sit, as `(x, z, turn)`, in meters and radians. Same values as
/// `seats` in `inn`.
const SEATS: [(f64, f64, f64); 5] = [
  (-4.0, 0.4, 0.0),
  (-2.8, 2.2, PI),
  (3.9, 3.1, PI),
  (4.9, 1.3, 0.0),
  (3.4, -2.2, 2.72),
];

/// Height of the seats patrons sit on, in meters. Same value as in `inn`.
const SEAT: f64 = 0.52;

/// The hours the one patron who sits here all day keeps. Same values as in `inn`.
const ALL_DAY: (f64, f64) = (9.0, 1.0);

/// The earliest the others come in, how much later the latest does, and when they go
/// home, as hours of the day. Same values as in `inn`.
const EVENING_FROM: f64 = 16.0;
/// See [`EVENING_FROM`].
const EVENING_SPREAD: f64 = 3.0;
/// See [`EVENING_FROM`].
const HOME_BY: f64 = 0.5;

/// The slightest patron's build and how much stouter the stoutest is. Same values as in
/// `inn`.
const GIRTH_LEAST: f64 = 0.9;
/// See [`GIRTH_LEAST`].
const GIRTH_RANGE: f64 = 0.3;

/// An inn's taproom: a counter with casks behind it, a fire, and tables where a few of
/// the town sit over their drink. It is nearly empty by day, fills up in the evening and
/// empties again after midnight.
pub fn inn(seed: u32) -> RoomPlan {
  let mut rng = Mulberry32::new(seed);
  // One sits here all day. The rest come in when work is done and go home to bed.
  let regular = usize::try_from(seed).map_or(0, |seed| seed % SEATS.len());
  let patrons: Vec<Item> = SEATS
    .iter()
    .enumerate()
    .map(|(index, (x, z, turn))| {
      let palette = Palette {
        tunic: Some(pick(&mut rng, &COATS)),
        cloak: Some(pick(&mut rng, &COATS)),
        hat: Some(pick(&mut rng, &HATS)).filter(|hat| !hat.is_empty()),
        girth: Some(GIRTH_LEAST + GIRTH_RANGE * rng.next_f64()),
        ..Palette::default()
      };
      let hours = if index == regular {
        ALL_DAY
      } else {
        (EVENING_FROM + rng.next_f64() * EVENING_SPREAD, HOME_BY)
      };
      let habits = Habits {
        hours: Some(hours),
        ..Habits::default()
      };

      person(*x, *z, *turn, palette, Some(SEAT), habits)
    })
    .collect();
  let keeper = Palette {
    tunic: Some("#d8c9a3"),
    cloak: Some("#7a4a3a"),
    hair: Some("#4a3324"),
    girth: Some(1.2),
    ..Palette::default()
  };
  let keeps_the_inn = Habits {
    trade: Some("innkeeper"),
    ..Habits::default()
  };
  let mut items = vec![
    counter(-2.5, -3.3, Some(5.5)),
    barrel(-5.9, -4.8),
    barrel(-4.9, -4.9),
    barrel(-3.9, -4.8),
    shelves(-1.6, -5.49, FACING_SOUTH),
    person(-2.4, -4.3, 0.0, keeper, None, keeps_the_inn),
    hearth(4.6, -4.9, None),
    rug(4.6, -2.6, 3.4, 2.0, None),
    stool(3.4, -2.2),
    stool(5.8, -2.4),
    table(-3.4, 1.3, Some(2.6), Some(1.1)),
    bench(-3.4, 0.4, Some(2.4)),
    bench(-3.4, 2.2, Some(2.4)),
    table(4.4, 2.2, Some(2.2), Some(1.1)),
    bench(4.4, 1.3, Some(2.0)),
    bench(4.4, 3.1, Some(2.0)),
    candle(-3.4, 1.3, None),
    candle(4.4, 2.2, None),
    // A place is laid wherever someone may sit, whether or not they are in tonight.
    tableware(-4.0, 1.0, Some(true), None),
    tableware(-2.8, 1.6, None, None),
    tableware(3.9, 2.5, Some(true), None),
    tableware(4.9, 1.9, None, None),
  ];

  items.extend(patrons);
  items.extend([
    sconce(-6.2, -5.5, FACING_SOUTH, None),
    sconce(1.4, -5.5, FACING_SOUTH, None),
    sconce(-7.0, 2.5, FACING_EAST, Some(false)),
    sconce(7.0, 2.5, FACING_WEST, Some(false)),
  ]);

  RoomPlan {
    title: "inn",
    outdoor: false,
    w: 14.0,
    d: 11.0,
    h: 4.2,
    wall: "#c8b996",
    floor: "#7d6a4c",
    planks: true,
    bare: false,
    cold: false,
    livestock: false,
    items,
  }
}
