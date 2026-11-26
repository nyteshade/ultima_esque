//! A village round a green. Mirrors `renderer/interiors/rooms/village-green.js`.

use crate::interiors::climate::Climate;
use crate::interiors::furnishing::Item;
use crate::interiors::furnishing::yard::{
  BuildingLook, building, cart, fence, haystack, paving, plot, tree, washing, well, woodpile,
};
use crate::interiors::place_key::PlaceKind;
use crate::interiors::regional_style::regional_style;
use crate::interiors::room_plan::RoomPlan;
use world::rng::Mulberry32;

/// Where cottages may stand, as `(x, z)` in meters. Same values as `plots` in
/// `villageGreen`.
const PLOTS: [(f64, f64); 7] = [
  (-22.0, 12.0),
  (22.0, 12.0),
  (-24.0, -10.0),
  (24.0, -10.0),
  (-8.0, -22.0),
  (10.0, -22.0),
  (0.0, 20.0),
];

/// The share of plots that are taken up, and the most cottages a village has. Same
/// values as in `villageGreen`.
const TAKEN: f64 = 0.8;
/// See [`TAKEN`].
const MOST_COTTAGES: usize = 6;

/// The share of temperate villages roofed in thatch, the colour of thatch and of the
/// tile the rest have; the share built of timber, and the colours of timber and of
/// plastered walls. Same values as in `villageGreen`.
const THATCHED: f64 = 0.7;
/// See [`THATCHED`].
const THATCH: &str = "#b89a52";
/// See [`THATCHED`].
const TILE: &str = "#7a4a3a";
/// See [`THATCHED`].
const TIMBERED: f64 = 0.4;
/// See [`THATCHED`].
const TIMBER_WALL: &str = "#8a6a42";
/// See [`THATCHED`].
const PLASTER_WALL: &str = "#c8b996";

/// A plot on the path from the gate is left open: one nearer the middle than this, along
/// x, and at least this far toward the gate, along z, in meters. Same values as in
/// `villageGreen`.
const PATH_HALF_WIDTH: f64 = 4.0;
/// See [`PATH_HALF_WIDTH`].
const PATH_FROM: f64 = 10.0;

/// A village: a handful of cottages around a green with a well, behind a low wall. Its
/// seed decides how many cottages there are, where they stand and what they are roofed
/// with, so no two villages are alike; the climate decides how it is built. Every other
/// figure is the one in `villageGreen` in village-green.js.
pub fn village_green(seed: u32, climate: Option<Climate>) -> RoomPlan {
  let mut rng = Mulberry32::new(seed);
  let region = climate.and_then(regional_style);
  let roof = match region {
    Some(region) => region.roofs[0],
    None if rng.next_f64() < THATCHED => THATCH,
    None => TILE,
  };
  let timber = match region {
    Some(region) => region.timber,
    None => rng.next_f64() < TIMBERED,
  };
  let leafy = region.is_none_or(|region| region.trees);
  // Every plot is drawn for, whether or not it is then within the six a village has.
  let taken: Vec<bool> = PLOTS.iter().map(|_| rng.next_f64() < TAKEN).collect();
  let plots: Vec<(f64, f64)> = PLOTS
    .iter()
    .zip(taken)
    .filter(|(_, taken)| *taken)
    .map(|(plot, _)| *plot)
    .take(MOST_COTTAGES)
    .collect();
  let mut items: Vec<Item> = vec![paving(0.0, 14.0, 5.0, 30.0, Some("#a89a78"))];
  let well_x = (rng.next_f64() - 0.5) * 8.0;

  items.push(well(well_x, -2.0 + (rng.next_f64() - 0.5) * 4.0));

  for (x, z) in plots {
    if x.abs() > PATH_HALF_WIDTH || z < PATH_FROM {
      let at = (
        x + (rng.next_f64() - 0.5) * 4.0,
        z + (rng.next_f64() - 0.5) * 3.0,
      );
      let w = 7.5 + rng.next_f64() * 2.5;
      let d = 6.5 + rng.next_f64();
      let h = 3.1 + rng.next_f64() * 0.5;
      let look = BuildingLook {
        to: Some(PlaceKind::Cottage),
        label: Some("cottage"),
        wall: Some(
          region.map_or(if timber { TIMBER_WALL } else { PLASTER_WALL }, |region| {
            region.walls[0]
          }),
        ),
        roof: Some(roof),
        timber: Some(timber),
        flat: Some(region.is_some_and(|region| region.flat)),
        sign: None,
      };

      items.push(building(at.0, at.1, w, d, h, look));
    }
  }

  items.extend([
    plot(-26.0, -4.0, 7.0, 5.0),
    plot(27.0, 10.0, 6.0, 6.0),
    washing(-17.0, -14.0, Some(5.0)),
    washing(19.0, 18.0, Some(4.0)),
    woodpile(-22.0, 12.0),
    woodpile(24.0, -6.0),
    cart(10.0, 18.0, Some(rng.next_f64() * 6.0)),
    haystack(-30.0, 22.0),
    haystack(-27.0, 25.0),
    haystack(30.0, -24.0),
    fence(-14.0, 26.0, Some(12.0)),
    fence(16.0, 26.0, Some(12.0)),
  ]);

  if leafy {
    let grove = 2 + world::js_number::to_int32((rng.next_f64() * 4.0).floor());

    for _ in 0..grove {
      let x = (rng.next_f64() - 0.5) * 24.0;
      let z = (rng.next_f64() - 0.5) * 12.0;
      let height = 5.0 + rng.next_f64() * 3.0;

      items.push(tree(x, z, Some(height), Some(rng.next_f64())));
    }

    items.push(tree(30.0, 24.0, Some(5.0), Some(rng.next_f64())));
  }

  RoomPlan {
    title: "village",
    outdoor: true,
    w: 70.0,
    d: 60.0,
    h: 2.0,
    wall: "#8e8a7c",
    floor: region.map_or("#7aa04c", |region| region.ground),
    planks: false,
    bare: region.is_some_and(|region| region.bare),
    cold: matches!(climate, Some(Climate::Cold | Climate::Boreal)),
    livestock: true,
    items,
  }
}
