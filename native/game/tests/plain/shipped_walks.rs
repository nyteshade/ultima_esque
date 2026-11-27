//! The walks this checkout ships through a forest, a town and a village's fields: each
//! reaches every waypoint and crosses the kind of place its description says. The places
//! are those `tools/bench/find-routes.mjs` lays the routes by, found here by the same rules.

use std::collections::BTreeSet;

use game::{ModelBook, Subject};
use models::{PROP_VARIANTS, PropSpecies, YardItem};
use render::{ChunkCoord, ThingSource};
use world::{Facing, Landmark};

use super::meridian::meridian;
use super::places::{FOREST_ROUTE, chunk_holding, route_waypoints, tile_meters};
use super::walked_route::WalkedRoute;
use world::wrap::nearest_wrapped_delta;

/// The walk through the streets of a walled town.
const TOWN_ROUTE: &str = "../bench/routes/through-a-town-on-foot.json";

/// The run over a village's fields.
const FARMLAND_ROUTE: &str = "../bench/routes/over-farmland-on-foot.json";

/// How far from a village the run over its fields may be, in tiles: as near as
/// find-routes.mjs looks for one, three times `PLOTS_REACH` (9 tiles).
const OWN_VILLAGE_WITHIN: f64 = 27.0;

/// The fields the run over a village's farmland crosses at the least. Same value as the
/// `fields >= 2` of find-routes.mjs.
const FIELDS_CROSSED: usize = 2;

/// How many trunks of each kind, broadleaf and conifer, a forest run passes close by, at the least.
const TRUNKS_OF_EACH_KIND: u32 = 12; // measured 19 of each on the final world; two-thirds of it, so a mixed forest stays mixed

/// The share of the run over a village's fields that is on standing crops, at the least.
const FARMLAND_SHARE: f64 = 0.075; // measured 0.113 of the reached ground on the final world; two-thirds of it, so the run stays a run through crops

/// How near a trunk counts as passing close by, in tiles: 5 m, a few strides, well inside
/// the 30 m the low camera sees to either side.
const CLOSE_BY_TILES: f64 = 0.5;

/// The town the town walk is laid in: the first town by name, as find-routes.mjs picks
/// it. Where it is in the manifest's list, and its record.
fn first_town_by_name() -> (usize, Landmark) {
  let world = meridian();
  let (index, town) = world
    .manifest
    .landmarks
    .iter()
    .enumerate()
    .filter(|(_, landmark)| landmark.kind == "town")
    .min_by(|(_, a), (_, b)| a.name.cmp(&b.name))
    .unwrap();

  (index, town.clone())
}

/// The village nearest a place in tiles, through the seams: where it is in the manifest's
/// list, its record, and how far off it is.
fn nearest_village(x: f64, y: f64) -> (usize, Landmark, f64) {
  let world = meridian();
  let (width, height) = (
    f64::from(world.manifest.width_tiles),
    f64::from(world.manifest.height_tiles),
  );
  let (index, village, away) = world
    .manifest
    .landmarks
    .iter()
    .enumerate()
    .filter(|(_, landmark)| landmark.kind == "village")
    .map(|(index, landmark)| {
      let away = nearest_wrapped_delta(landmark.x, x, width)
        .hypot(nearest_wrapped_delta(landmark.y, y, height));

      (index, landmark, away)
    })
    .min_by(|a, b| a.2.total_cmp(&b.2))
    .unwrap();

  (index, village.clone(), away)
}

/// Where each thing of the landmark at `index` that `wanted` picks stands, in tiles.
fn standing_at(index: usize, wanted: impl Fn(&Subject) -> bool) -> Vec<(f64, f64)> {
  WalkedRoute::land()
    .site(index)
    .unwrap()
    .standings
    .iter()
    .filter(|stood| wanted(&stood.subject))
    .map(|stood| (stood.x / tile_meters(), stood.z / tile_meters()))
    .collect()
}

#[test]
fn the_forest_run_leaves_a_clearing_and_goes_under_the_trees_to_every_waypoint() {
  let walk = WalkedRoute::of(FOREST_ROUTE);

  walk.assert_reached_all(FOREST_ROUTE);
  // It starts on the grass of the clearing, and all but that is under forest.
  assert!(walk.share_on("grass") > 0.0 && walk.share_on("grass") < 0.1);
  assert!(
    walk.share_on("forest") > 0.9,
    "{} of it under forest",
    walk.share_on("forest")
  );
  assert!(
    (walk.share_on("forest") + walk.share_on("grass") - 1.0).abs() < 1e-9,
    "it left the forest and its clearing"
  );

  // Trunks pass close by, and the forest is mixed: of the trees the land stands in the
  // chunks the run crosses, broadleaves and conifers both come within a few strides.
  let land = WalkedRoute::land();
  let chunks: BTreeSet<(u32, u32)> = walk
    .places
    .iter()
    .map(|(x, y)| {
      let chunk = chunk_holding(*x, *y);

      (chunk.cx, chunk.cy)
    })
    .collect();
  let chunk_tiles = f64::from(meridian().manifest.chunk_tiles);
  let (mut broadleaves, mut conifers) = (0, 0);

  for (cx, cy) in chunks {
    let things = land.chunk(ChunkCoord { cx, cy }).unwrap();

    for thing in &things.things {
      if thing.model.0 >= ModelBook::prop_count() {
        continue;
      }

      let species = PropSpecies::ALL[usize::try_from(thing.model.0 / PROP_VARIANTS).unwrap()];
      let at = (
        f64::from(cx) * chunk_tiles + f64::from(thing.place[0]) / tile_meters(),
        f64::from(cy) * chunk_tiles + f64::from(thing.place[2]) / tile_meters(),
      );

      if walk.nearest_to(at.0, at.1) > CLOSE_BY_TILES {
        continue;
      }

      match species {
        PropSpecies::BroadleafA | PropSpecies::BroadleafB => broadleaves += 1,
        PropSpecies::ConiferA | PropSpecies::ConiferB => conifers += 1,
        _ => {}
      }
    }
  }

  assert!(
    broadleaves >= TRUNKS_OF_EACH_KIND && conifers >= TRUNKS_OF_EACH_KIND,
    "{broadleaves} broadleaves and {conifers} conifers close by"
  );
}

#[test]
fn the_town_walk_goes_from_the_gate_to_the_fountain_and_never_leaves_the_walls() {
  let walk = WalkedRoute::of(TOWN_ROUTE);
  let (index, town) = first_town_by_name();
  let (half_x, half_y) = town.half_extent_on_map();
  let gate = town.gate.unwrap();
  // The town's water: a fountain, or in some towns the cistern its conduit fills
  // (`models::Site::town` gives a share of towns each).
  let fountain = standing_at(index, |subject| {
    matches!(
      subject,
      Subject::Yard(YardItem::Fountain | YardItem::Cistern)
    )
  });

  walk.assert_reached_all(TOWN_ROUTE);
  assert_eq!(town.model, "town");

  // Inside the walls in every frame: within the town's own ground on the map.
  for (x, y) in &walk.places {
    assert!(
      (x - town.x).abs() < half_x && (y - town.y).abs() < half_y,
      "outside {}'s walls at {x}, {y}",
      town.name
    );
  }

  // From just inside the gate, round the town's water within a few strides of it, and
  // out along the cross street most of the way to the wall.
  assert_eq!(fountain.len(), 1);
  assert!(walk.nearest_to(gate.x, gate.y) < 1.5);
  assert!(walk.nearest_to(fountain[0].0, fountain[0].1) < 0.75);

  // The cross street runs across the town's front: east and west in a town whose gate
  // looks north or south, north and south in one whose gate looks east or west.
  let (along_x, half_across) = match town.facing {
    Facing::North | Facing::South => (true, half_x),
    Facing::East | Facing::West => (false, half_y),
    other => panic!("a town faces {other:?}, not one of the four ways a wall stands"),
  };
  let furthest = walk
    .places
    .iter()
    .map(|place| {
      if along_x {
        (place.0 - fountain[0].0).abs()
      } else {
        (place.1 - fountain[0].1).abs()
      }
    })
    .fold(0.0, f64::max);

  assert!(
    furthest > half_across / 2.0,
    "{furthest} tiles along the cross street"
  );
}

#[test]
fn the_farmland_run_crosses_two_fields_of_a_villages_farmland_and_never_enters_the_village() {
  let walk = WalkedRoute::of(FARMLAND_ROUTE);
  let waypoints = route_waypoints(FARMLAND_ROUTE);
  let middle = (
    (waypoints[0][0] + waypoints[waypoints.len() - 1][0]) / 2.0,
    (waypoints[0][1] + waypoints[waypoints.len() - 1][1]) / 2.0,
  );
  let (_, village, away) = nearest_village(middle.0, middle.1);

  walk.assert_reached_all(FARMLAND_ROUTE);
  assert_eq!(village.model, "village");
  // The fields are the village's own: it lies within reach of the middle of the run.
  assert!(
    away < OWN_VILLAGE_WITHIN,
    "{} is {away} tiles off",
    village.name
  );
  // Through standing crops for a share of the way, and into a field from outside it at
  // least twice: across two fields or more, through the gaps in their hedges.
  assert!(
    walk.share_on("farmland") >= FARMLAND_SHARE,
    "{} of it on farmland",
    walk.share_on("farmland")
  );

  let fields = walk.entries_onto("farmland");

  assert!(fields >= FIELDS_CROSSED, "into farmland {fields} times");

  // Never into the village itself.
  let (half_x, half_y) = village.half_extent_on_map();

  assert!(
    walk
      .places
      .iter()
      .all(|(x, y)| (x - village.x).abs() > half_x || (y - village.y).abs() > half_y)
  );
}
