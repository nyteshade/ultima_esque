//! The walks this checkout ships through a forest, a town and a village's fields: each
//! reaches every waypoint and crosses the kind of place its description says.

use std::collections::BTreeSet;

use game::{ModelBook, Subject};
use models::{BuildingKind, Monument, PROP_VARIANTS, PropSpecies, YardItem};
use render::{ChunkCoord, ThingSource};
use world::Landmark;

use super::meridian::meridian;
use super::walked_route::WalkedRoute;

/// The run from a clearing into the forest and through it.
const FOREST_ROUTE: &str = "../bench/routes/through-a-forest.json";

/// The walk through the streets of a walled town.
const TOWN_ROUTE: &str = "../bench/routes/through-a-town-on-foot.json";

/// The run over a village's fields.
const FARMLAND_ROUTE: &str = "../bench/routes/over-farmland-on-foot.json";

/// The town the town walk's description names, and the village the farmland run's does.
const TOWN: &str = "Ulwick";
/// See [`TOWN`].
const VILLAGE: &str = "Little Cinmouth";

/// One tile, in metres: Meridian's.
const TILE: f64 = 10.0;

/// The side of one of Meridian's chunks, in tiles.
const CHUNK_TILES: f64 = 32.0;

/// How near a trunk counts as passing close by, in tiles: 5 m, a few strides, well inside
/// the 30 m the low camera sees to either side.
const CLOSE_BY_TILES: f64 = 0.5;

/// The column or row of the chunk a place in tiles is in. The walks here stay on the map.
fn chunk_of(tiles: f64) -> u32 {
  let chunk = (tiles / CHUNK_TILES).floor();

  (0..16).find(|index| f64::from(*index) == chunk).unwrap()
}

/// Where the landmark called `name` is in the manifest's list, and its record.
fn landmark(name: &str) -> (usize, Landmark) {
  let world = meridian();
  let index = world
    .manifest
    .landmarks
    .iter()
    .position(|landmark| landmark.name == name)
    .unwrap();

  (index, world.manifest.landmarks[index].clone())
}

/// Where each thing of the landmark at `index` that `wanted` picks stands, in tiles.
fn standing_at(index: usize, wanted: impl Fn(&Subject) -> bool) -> Vec<(f64, f64)> {
  WalkedRoute::land()
    .site(index)
    .unwrap()
    .standings
    .iter()
    .filter(|stood| wanted(&stood.subject))
    .map(|stood| (stood.x / TILE, stood.z / TILE))
    .collect()
}

#[test]
fn the_forest_run_leaves_a_clearing_and_goes_under_the_trees_to_every_waypoint() {
  let walk = WalkedRoute::of(FOREST_ROUTE);

  assert_eq!(
    walk.summary,
    "a run of 27.2 tiles that reached 6 of 6 waypoints"
  );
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
    .map(|(x, y)| (chunk_of(*x), chunk_of(*y)))
    .collect();
  let (mut broadleaves, mut conifers) = (0, 0);

  for (cx, cy) in chunks {
    let things = land.chunk(ChunkCoord { cx, cy }).unwrap();

    for thing in &things.things {
      if thing.model.0 >= ModelBook::prop_count() {
        continue;
      }

      let species = PropSpecies::ALL[usize::try_from(thing.model.0 / PROP_VARIANTS).unwrap()];
      let at = (
        f64::from(cx) * CHUNK_TILES + f64::from(thing.place[0]) / TILE,
        f64::from(cy) * CHUNK_TILES + f64::from(thing.place[2]) / TILE,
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
    broadleaves >= 20 && conifers >= 20,
    "{broadleaves} broadleaves and {conifers} conifers close by"
  );
}

#[test]
fn the_town_walk_goes_from_the_gate_to_the_fountain_and_never_leaves_the_walls() {
  let walk = WalkedRoute::of(TOWN_ROUTE);
  let (index, town) = landmark(TOWN);
  let (half_x, half_y) = town.half_extent_on_map();
  let gate = town.gate.unwrap();
  let fountain = standing_at(index, |subject| {
    matches!(subject, Subject::Yard(YardItem::Fountain))
  });

  assert_eq!(
    walk.summary,
    "a walk of 15.6 tiles that reached 8 of 8 waypoints"
  );
  assert_eq!(town.model, "town");

  // Inside the walls in every frame: within the town's own ground on the map.
  for (x, y) in &walk.places {
    assert!(
      (x - town.x).abs() < half_x && (y - town.y).abs() < half_y,
      "outside {TOWN}'s walls at {x}, {y}"
    );
  }

  // From just inside the gate, round the one fountain within a few strides of it, and
  // out along the cross street most of the way to the wall.
  assert_eq!(fountain.len(), 1);
  assert!(walk.nearest_to(gate.x, gate.y) < 1.5);
  assert!(walk.nearest_to(fountain[0].0, fountain[0].1) < 0.75);

  let furthest = walk
    .places
    .iter()
    .map(|place| (place.0 - fountain[0].0).abs())
    .fold(0.0, f64::max);

  assert!(
    furthest > half_x / 2.0,
    "{furthest} tiles along the cross street"
  );
}

#[test]
fn the_farmland_run_crosses_the_villages_fields_past_its_scarecrow_to_its_mill() {
  let walk = WalkedRoute::of(FARMLAND_ROUTE);
  let (index, village) = landmark(VILLAGE);
  let scarecrow = standing_at(index, |subject| {
    matches!(subject, Subject::Monument(Monument::Scarecrow))
  });
  let mill = standing_at(
    index,
    |subject| matches!(subject, Subject::Building { plan, .. } if plan.kind == BuildingKind::Windmill),
  );
  let last = *walk.places.last().unwrap();

  assert_eq!(
    walk.summary,
    "a run of 21.3 tiles that reached 7 of 7 waypoints"
  );
  assert_eq!(village.model, "village");
  // Through standing crops for a third of the way and over the grass between the
  // fields for the rest.
  assert!(
    walk.share_on("farmland") > 0.3,
    "{} of it on farmland",
    walk.share_on("farmland")
  );
  assert!((walk.share_on("farmland") + walk.share_on("grass") - 1.0).abs() < 1e-9);
  // Past the scarecrow at the start and up to the mill at the end, never into the
  // village itself.
  assert_eq!((scarecrow.len(), mill.len()), (1, 1));
  assert!(walk.nearest_to(scarecrow[0].0, scarecrow[0].1) < 2.5);
  assert!((last.0 - mill[0].0).hypot(last.1 - mill[0].1) < 2.5);

  let (half_x, half_y) = village.half_extent_on_map();

  assert!(
    walk
      .places
      .iter()
      .all(|(x, y)| (x - village.x).abs() > half_x || (y - village.y).abs() > half_y)
  );
}
