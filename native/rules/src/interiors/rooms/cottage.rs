//! A cottage. Mirrors `renderer/interiors/rooms/cottage.js`.

use crate::interiors::furnishing::furniture::{
  Habits, barrel, bed, bench, candle, cat, crate_of, hearth, person, rug, sconce, shelves, stool,
  table, tableware,
};
use crate::interiors::furnishing::{Item, Palette};
use crate::interiors::pick::pick;
use crate::interiors::room_plan::RoomPlan;
use crate::interiors::wall_spot::{FACING_EAST, FACING_SOUTH, FACING_WEST};
use world::rng::Mulberry32;

/// Colours of blankets and rugs. Same values as `BLANKETS` in cottage.js.
const BLANKETS: [&str; 5] = ["#8a3b34", "#3f5f7a", "#4a6a4a", "#7a5a8a", "#b08a3a"];

/// Colours a cottager wears. Same values as `TUNICS`.
const TUNICS: [&str; 6] = [
  "#8a7a4a", "#7a4a3a", "#4a6a4a", "#5a4a7a", "#3f5f7a", "#6a6a6a",
];

/// Colours of a cottager's hair. Same values as `HAIR`.
const HAIR: [&str; 5] = ["#2a2018", "#4a3324", "#7a5a34", "#b08a4a", "#8a8a8a"];

/// Wall colours. Same values as in `cottage`.
const WALLS: [&str; 3] = ["#c8b996", "#d8cdb4", "#bfb08c"];

/// Floor colours. Same values as in `cottage`.
const FLOORS: [&str; 3] = ["#7d6a4c", "#86704e", "#6f5d44"];

/// Colours of the cat. Same values as in `cottage`.
const CATS: [&str; 3] = ["#3a3430", "#b8743a", "#d9d4c6"];

/// The shares of cottages that are roomy, keep a barrel and not crates, keep a cat, and
/// have someone at home. Same values as in `cottage`.
const ROOMY: f64 = 0.4;
/// See [`ROOMY`].
const BARREL: f64 = 0.5;
/// See [`ROOMY`].
const CAT: f64 = 0.55;
/// See [`ROOMY`].
const AT_HOME: f64 = 0.75;

/// Width and depth of a roomy cottage and of a snug one, and the wall height, in
/// meters. Same values as in `cottage`.
const ROOMY_SIZE: (f64, f64) = (9.5, 8.0);
/// See [`ROOMY_SIZE`].
const SNUG_SIZE: (f64, f64) = (8.0, 7.0);
/// See [`ROOMY_SIZE`].
const HEIGHT: f64 = 3.6;

/// How far behind the middle the hearth and the back-wall torch stand in a roomy
/// cottage and in a snug one, in meters. Same values as in `cottage`.
const HEARTH_BACK: (f64, f64) = (3.4, 2.9);
/// See [`HEARTH_BACK`].
const TORCH_BACK: (f64, f64) = (4.0, 3.5);

/// Where the bed stands: how far to the side, and along z, in meters. Same values as in
/// `cottage`.
const BED_ASIDE: f64 = -3.0;
/// See [`BED_ASIDE`].
const BED_Z: f64 = -1.9;

/// Where the table stands, to the side and along z, in meters; everything laid on or by
/// it is placed from here. Same values as in `cottage`.
const TABLE_ASIDE: f64 = 2.2;
/// See [`TABLE_ASIDE`].
const TABLE_Z: f64 = 0.6;

/// A cottage: one room with a bed, a table and a fire.
///
/// Its seed decides which side the bed is on, the colours of the walls, blanket and rug,
/// whether the household keeps a barrel or a stack of crates, whether anyone is home and
/// what they look like, so the houses along a street are not all one house.
pub fn cottage(seed: u32) -> RoomPlan {
  let mut rng = Mulberry32::new(seed);
  let side = if rng.next_f64() < 0.5 { -1.0 } else { 1.0 };
  let roomy = rng.next_f64() < ROOMY;
  let either = |sizes: (f64, f64)| if roomy { sizes.0 } else { sizes.1 };
  let (w, d) = if roomy { ROOMY_SIZE } else { SNUG_SIZE };
  let edge = w / 2.0;
  let wall = pick(&mut rng, &WALLS);
  let floor = pick(&mut rng, &FLOORS);
  let mut items: Vec<Item> = vec![
    hearth(1.6 * side, -either(HEARTH_BACK), Some(2.2)),
    bed(BED_ASIDE * side, BED_Z, Some(pick(&mut rng, &BLANKETS))),
    rug(-0.6 * side, 0.4, 2.6, 1.8, Some(pick(&mut rng, &BLANKETS))),
    table(TABLE_ASIDE * side, TABLE_Z, Some(1.6), Some(1.0)),
    bench(TABLE_ASIDE * side, 1.5, Some(1.5)),
    if rng.next_f64() < BARREL {
      barrel(-3.3 * side, 2.6)
    } else {
      crate_of(-3.2 * side, 2.5, None)
    },
    candle(TABLE_ASIDE * side, TABLE_Z, None),
    tableware(TABLE_ASIDE * side + 0.45, 0.85, Some(true), None),
    stool(0.9 * side, 0.7),
  ];

  if rng.next_f64() < CAT {
    items.push(cat(
      1.6 * side + 0.9,
      -either(HEARTH_BACK) + 1.5,
      Some(pick(&mut rng, &CATS)),
    ));
  }

  items.push(shelves(
    side * (edge - 0.01),
    -1.4,
    if side > 0.0 { FACING_WEST } else { FACING_EAST },
  ));

  if rng.next_f64() < AT_HOME {
    let palette = Palette {
      tunic: Some(pick(&mut rng, &TUNICS)),
      cloak: Some(pick(&mut rng, &TUNICS)),
      hair: Some(pick(&mut rng, &HAIR)),
      ..Palette::default()
    };
    let habits = Habits {
      bed: Some((BED_ASIDE * side, BED_Z)),
      ..Habits::default()
    };

    items.push(person(-0.4 * side, -1.2, 0.2 * side, palette, None, habits));
  }

  items.push(sconce(-1.8 * side, -either(TORCH_BACK), FACING_SOUTH, None));

  RoomPlan {
    title: "cottage",
    outdoor: false,
    w,
    d,
    h: HEIGHT,
    wall,
    floor,
    planks: true,
    bare: false,
    cold: false,
    livestock: false,
    items,
  }
}
