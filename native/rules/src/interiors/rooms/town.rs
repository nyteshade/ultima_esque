//! A walled town. Mirrors `renderer/interiors/rooms/town.js`.

use crate::interiors::climate::Climate;
use crate::interiors::furnishing::furniture::{Habits, person};
use crate::interiors::furnishing::yard::{
  BuildingLook, building, cart, fountain, lamp, paving, stall, tree, well,
};
use crate::interiors::furnishing::{Item, Palette};
use crate::interiors::pick::{count, pick};
use crate::interiors::place_key::PlaceKind;
use crate::interiors::regional_style::regional_style;
use crate::interiors::room_plan::RoomPlan;
use std::f64::consts::PI;
use world::js_number::element;
use world::rng::Mulberry32;

/// A building style a temperate town can be built in: wall colours, roof colours and
/// whether it is timber.
type Style = ([&'static str; 3], [&'static str; 3], bool);

/// Building styles a town can be built in. Same values as `STYLES` in town.js.
const STYLES: [Style; 3] = [
  (
    ["#d8cdb4", "#cdbf9f", "#e0d6bf"],
    ["#9c4a34", "#8a3f2e", "#a85a3a"],
    false,
  ),
  (
    ["#c9c4b8", "#b9b3a6", "#d6d1c4"],
    ["#4f5d7a", "#5a6680", "#465068"],
    false,
  ),
  (
    ["#8a6a42", "#7a5c38", "#96744a"],
    ["#b89a52", "#a88a48", "#c2a45c"],
    true,
  ),
];

/// Colours of the stalls' awnings. Same values as `AWNINGS`.
const AWNINGS: [&str; 5] = ["#b5483a", "#3f6f8a", "#c9a24a", "#5a8a4a", "#7a4a7a"];

/// What stallholders wear. Same values as `APRONS`.
const APRONS: [&str; 5] = ["#8a7a4a", "#4a6a4a", "#7a4a3a", "#3f5f7a", "#d8c9a3"];

/// Where the streets of houses run, along x, and the plots of each along z, in meters.
/// Same values as in `town`.
const STREETS: [f64; 6] = [-46.0, -32.0, -18.0, 18.0, 32.0, 46.0];
/// See [`STREETS`].
const PLOTS: [f64; 3] = [30.0, 12.0, -8.0];

/// Where the market's stalls may stand, as `(x, z)` in meters; a town has the first few.
/// Same values as in `town`.
const PITCHES: [(f64, f64); 5] = [
  (-8.0, 4.0),
  (8.0, 4.0),
  (-8.0, -8.0),
  (8.0, -8.0),
  (-10.0, -2.0),
];

/// The share of plots that are built on; the share of houses with an upper floor and
/// how much taller that makes them, in meters; and the share of towns with a fountain
/// in the square, the rest having a well. Same values as in `town`.
const BUILT: f64 = 0.84;
/// See [`BUILT`].
const UPPER_FLOOR: f64 = 0.3;
/// See [`BUILT`].
const UPPER_FLOOR_HEIGHT: f64 = 2.9;
/// See [`BUILT`].
const FOUNTAIN: f64 = 0.6;

/// The colour of the town's stone wall, of its grass, of its own hall's roof and of its
/// guards' cloaks and inn sign. Same values as in `town`.
const WALL: &str = "#a9a59b";
/// See [`WALL`].
const GRASS: &str = "#6f9a47";
/// See [`WALL`].
const TOWN_RED: &str = "#6a2f3f";

/// A walled town: a main street from the gate to a market square, with rows of houses
/// on both sides, a common hall, an inn and a chapel. Every house can be entered.
///
/// No two towns are the same. A town's seed decides its building style, which side the
/// inn and chapel stand on, which plots are built on and how big each house is, how many
/// stalls the market has, and where its trees grow. Outside temperate country the
/// climate decides how it is built. Every other figure is the one in `town` in town.js.
pub fn town(seed: u32, climate: Option<Climate>) -> RoomPlan {
  let mut rng = Mulberry32::new(seed);
  let local = element(&STYLES, (rng.next_f64() * count(STYLES.len())).floor());
  let region = climate.and_then(regional_style);
  let (walls, roofs, timber) = region.map_or(local.unwrap_or(STYLES[0]), |region| {
    (region.walls, region.roofs, region.timber)
  });
  let flat = region.is_some_and(|region| region.flat);
  let leafy = region.is_none_or(|region| region.trees);
  let flip = if rng.next_f64() < 0.5 { -1.0 } else { 1.0 };
  let mut houses: Vec<Item> = Vec::new();

  for x in STREETS {
    for z in PLOTS {
      if rng.next_f64() < BUILT {
        let at = (
          x + (rng.next_f64() - 0.5) * 4.0,
          z + (rng.next_f64() - 0.5) * 4.0,
        );
        let w = 7.0 + rng.next_f64() * 3.5;
        let d = 6.5 + rng.next_f64() * 2.0;
        let upper = if rng.next_f64() < UPPER_FLOOR {
          UPPER_FLOOR_HEIGHT
        } else {
          0.0
        };
        let h = 3.3 + upper + rng.next_f64() * 0.6;
        let look = BuildingLook {
          to: Some(PlaceKind::Cottage),
          label: Some("house"),
          wall: Some(pick(&mut rng, &walls)),
          roof: Some(pick(&mut rng, &roofs)),
          timber: Some(timber),
          flat: Some(flat),
          sign: None,
        };

        houses.push(building(at.0, at.1, w, d, h, look));
      } else if leafy {
        let at = (
          x + (rng.next_f64() - 0.5) * 6.0,
          z + (rng.next_f64() - 0.5) * 6.0,
        );
        let height = 5.5 + rng.next_f64() * 3.0;

        houses.push(tree(at.0, at.1, Some(height), Some(rng.next_f64())));
      }
    }
  }

  let stalls = stalls(&mut rng);
  let trees: Vec<Item> = (0..if leafy {
    3 + world::js_number::to_int32((rng.next_f64() * 5.0).floor())
  } else {
    0
  })
    .map(|_| {
      let x = (if rng.next_f64() < 0.5 { -1.0 } else { 1.0 }) * (8.0 + rng.next_f64() * 4.0);
      let z = 16.0 + rng.next_f64() * 22.0;
      let height = 5.0 + rng.next_f64() * 3.0;

      tree(x, z, Some(height), Some(rng.next_f64()))
    })
    .collect();
  let livery = Palette {
    tunic: Some("#6a6f76"),
    hose: Some("#4a4f56"),
    cloak: Some(TOWN_RED),
    ..Palette::default()
  };
  let guard = Habits {
    trade: Some("guard"),
    ..Habits::default()
  };
  let mut items = vec![
    paving(0.0, 12.0, 9.0, 72.0, None),
    paving(0.0, -2.0, 100.0, 7.0, None),
    paving(0.0, -2.0, 26.0, 22.0, Some("#bdb39a")),
    if rng.next_f64() < FOUNTAIN {
      fountain(0.0, -2.0)
    } else {
      well(0.0, -2.0)
    },
  ];

  items.extend(stalls);
  items.push(cart(11.0 * flip, -3.0, Some(rng.next_f64() * 6.0)));
  items.push(cart(-20.0 * flip, 28.0, Some(rng.next_f64() * 6.0)));
  items.extend([
    lamp(-14.0, 10.0),
    lamp(14.0, 10.0),
    lamp(-14.0, -14.0),
    lamp(14.0, -14.0),
    lamp(-6.0, 34.0),
    lamp(6.0, 34.0),
    person(-4.6, 44.5, PI, livery, None, guard),
    person(4.6, 44.5, PI, livery, None, guard),
    well(-24.0 * flip, 21.0),
  ]);
  items.push(building(
    0.0,
    -36.0,
    22.0,
    11.0,
    6.0,
    BuildingLook {
      to: Some(PlaceKind::Hall),
      label: Some("common hall"),
      roof: Some(if region.is_some() {
        pick(&mut rng, &roofs)
      } else {
        TOWN_RED
      }),
      flat: Some(flat),
      ..BuildingLook::default()
    },
  ));
  items.push(building(
    -32.0 * flip,
    -34.0,
    12.0,
    12.0,
    7.0,
    BuildingLook {
      to: Some(PlaceKind::Sanctum),
      label: Some("chapel"),
      wall: Some("#d9d6cc"),
      roof: Some("#4f5d7a"),
      ..BuildingLook::default()
    },
  ));
  items.push(building(
    32.0 * flip,
    -34.0,
    14.0,
    9.0,
    4.5,
    BuildingLook {
      to: Some(PlaceKind::Inn),
      label: Some("inn"),
      roof: Some(pick(&mut rng, &roofs)),
      flat: Some(flat),
      sign: Some(TOWN_RED),
      ..BuildingLook::default()
    },
  ));
  items.extend(houses);
  items.extend(trees);

  if leafy {
    items.push(tree(-52.0, -20.0, Some(6.0), Some(rng.next_f64())));
    items.push(tree(52.0, -18.0, Some(7.0), Some(rng.next_f64())));
  }

  RoomPlan {
    title: "town",
    outdoor: true,
    w: 116.0,
    d: 96.0,
    h: 5.0,
    wall: WALL,
    floor: region.map_or(GRASS, |region| region.ground),
    planks: false,
    bare: region.is_some_and(|region| region.bare),
    cold: matches!(climate, Some(Climate::Cold | Climate::Boreal)),
    livestock: false,
    items,
  }
}

/// The market's stalls, each with whoever keeps it standing behind it through the day
/// and packing up at dusk.
fn stalls(rng: &mut Mulberry32) -> Vec<Item> {
  let open = 2 + world::js_number::to_int32((rng.next_f64() * 4.0).floor());
  let mut items = Vec::new();

  for (index, (x, z)) in (0_u8..)
    .zip(PITCHES)
    .take(usize::try_from(open).unwrap_or(0))
  {
    let apron = |at: u8| APRONS.get(usize::from(at) % APRONS.len()).copied();
    let palette = Palette {
      tunic: apron(index),
      cloak: apron(index + 2),
      hat: Some(if index % 2 == 0 { "straw" } else { "cap" }),
      skirt: Some(index % 3 == 1),
      girth: Some(1.0 + 0.1 * f64::from(index % 3)),
      ..Palette::default()
    };
    let habits = Habits {
      hours: Some((6.5, 18.5)),
      trade: Some("trader"),
      ..Habits::default()
    };

    items.push(stall(x, z, Some(pick(rng, &AWNINGS))));
    items.push(person(x + 0.3, z - 1.25, 0.0, palette, None, habits));
  }

  items
}
