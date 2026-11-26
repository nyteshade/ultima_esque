//! Routes of both kinds, and the avatar's progress along a walked one.

use std::path::Path;
use std::sync::Arc;

use game::{
  BenchPilot, BenchRoute, FIXED_STEP_SECONDS, GameError, Land, RouteWalk, WalkRoute, land_solids,
};
use world::WorldSampler;

use super::meridian::meridian;

/// Width over height of the display this is built on, 3456 by 2234.
const ASPECT: f64 = 3456.0 / 2234.0;

/// The tide at mean sea level, in meters above it: no route here turns on the tide.
const MEAN_TIDE: f64 = 0.0;

/// The walked route this checkout ships, from this crate's folder (`native/game`).
const WALK_ROUTE: &str = "../bench/routes/over-the-seam-on-foot.json";

/// The flown route this checkout ships.
const FLIGHT_ROUTE: &str = "../bench/routes/across-the-map.json";

/// The low flight over the water this checkout ships.
const COAST_ROUTE: &str = "../bench/routes/low-along-the-coast.json";

/// A walk route as JSON with one entry given another value.
fn walk_with(entry: &str, value: &str) -> String {
  let entries = [
    ("kind", "\"walk\""),
    ("description", "\"a test\""),
    ("running", "true"),
    ("viewWidthTiles", "3"),
    ("pitchDegrees", "-12"),
    ("mostSeconds", "2"),
    ("waypointsTiles", "[[172, 177], [174, 177]]"),
  ];
  let body: Vec<String> = entries
    .iter()
    .map(|(name, default)| {
      format!(
        "\"{name}\": {}",
        if *name == entry { value } else { default }
      )
    })
    .collect();

  format!("{{{}}}", body.join(", "))
}

/// The walk route of [`walk_with`], read.
fn walk_route(entry: &str, value: &str) -> WalkRoute {
  match BenchRoute::parse(&walk_with(entry, value)).unwrap() {
    BenchRoute::Walk(route) => route,
    BenchRoute::Flight(_) => panic!("a walk was read as a flight"),
  }
}

#[test]
fn a_file_that_names_no_kind_is_a_flight_and_one_that_says_walk_is_a_walk() {
  let shipped = |file: &str| BenchRoute::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(file));

  assert!(matches!(shipped(FLIGHT_ROUTE), Ok(BenchRoute::Flight(_))));
  assert!(matches!(shipped(WALK_ROUTE), Ok(BenchRoute::Walk(_))));

  // The walks through a town's streets and over a village's fields.
  for walk in [
    "../bench/routes/through-a-town-on-foot.json",
    "../bench/routes/over-farmland-on-foot.json",
  ] {
    assert!(matches!(shipped(walk), Ok(BenchRoute::Walk(_))), "{walk}");
  }
  assert!(matches!(
    shipped("../bench/routes/no-such-route.json"),
    Err(GameError::ReadRoute { .. })
  ));

  let flight = "{\"kind\": \"flight\", \"description\": \"x\", \"speedMetersPerSecond\": 40, \
                \"heightMeters\": 50, \"pitchDegrees\": -5, \"waypointsTiles\": [[0, 0], [1, 1]]}";

  assert!(matches!(
    BenchRoute::parse(flight),
    Ok(BenchRoute::Flight(_))
  ));
}

#[test]
fn a_walk_reads_its_pace_view_time_and_waypoints() {
  let route = walk_route("", "");

  assert_eq!(route.description, "a test");
  assert!(route.running);
  assert_eq!(route.view_width_tiles.to_bits(), 3.0_f64.to_bits());
  assert_eq!(route.pitch_degrees.to_bits(), (-12.0_f64).to_bits());
  assert_eq!(route.most_seconds.to_bits(), 2.0_f64.to_bits());
  assert_eq!(route.waypoints_tiles, vec![[172.0, 177.0], [174.0, 177.0]]);
}

#[test]
fn a_route_that_cannot_be_followed_is_refused_saying_why() {
  let refused = [
    (
      walk_with("kind", "\"swim\""),
      "kind is \"swim\", expected \"walk\" or \"flight\"",
    ),
    (walk_with("kind", "7"), "kind is 7"),
    (walk_with("viewWidthTiles", "0"), "viewWidthTiles is 0"),
    (walk_with("mostSeconds", "-1"), "mostSeconds is -1"),
    (
      walk_with("pitchDegrees", "95"),
      "pitchDegrees is 95, expected -89 to 89",
    ),
    (
      walk_with("waypointsTiles", "[[1, 2]]"),
      "1 waypoints, expected at least 2",
    ),
    (
      walk_with("waypointsTiles", "[[1, 2], [1, 2]]"),
      "waypoint 1,2 twice in a row",
    ),
    (walk_with("running", "\"yes\""), "invalid type"),
    (
      walk_with("description", "\"x\", \"speed\": 3"),
      "unknown field",
    ),
    ("not json".to_owned(), "expected"),
  ];
  let mut checked = 0;

  for (text, expected) in refused {
    let error = BenchRoute::parse(&text).unwrap_err();

    assert!(error.contains(expected), "{text}: {error}");
    checked += 1;
  }

  assert_eq!(checked, 10);
}

#[test]
fn a_walk_ends_on_its_last_waypoint_and_two_runs_of_it_are_the_same_frames() {
  let follow = || {
    let mut walk = RouteWalk::new(
      walk_route("mostSeconds", "20"),
      meridian(),
      None,
      ASPECT,
      MEAN_TIDE,
    )
    .unwrap();
    let mut frames = Vec::new();

    while let Some(frame) = walk.next_frame().unwrap() {
      frames.push(frame);
    }

    (walk, frames)
  };
  let (mut walk, frames) = follow();
  let (_, again) = follow();
  let last = frames.last().unwrap().figure.unwrap();

  assert_eq!(frames, again);
  assert_eq!(walk.waypoints_reached(), 1);
  // Two tiles at a run: under two seconds of frames, and the avatar ends within half a
  // tile of the waypoint, on its tile.
  assert!(
    frames.len() > 60 && frames.len() < 240,
    "{} frames",
    frames.len()
  );
  assert!((last.east_meters / 10.0 - 174.0).hypot(last.south_meters / 10.0 - 177.0) < 0.5);
  assert!(
    (walk.walked_tiles() - 1.5).abs() < 0.3,
    "walked {}",
    walk.walked_tiles()
  );
  assert!(frames.iter().all(|frame| frame.figure.is_some()));
  assert!(
    walk.next_frame().unwrap().is_none(),
    "a finished walk stays finished"
  );
}

#[test]
fn a_walk_that_runs_out_of_time_stops_where_it_is() {
  // A walk, not a run, has half a second: 60 frames and the one at the start.
  let mut route = walk_route("mostSeconds", "0.5");

  route.running = false;

  let mut walk = RouteWalk::new(route, meridian(), None, ASPECT, MEAN_TIDE).unwrap();
  let mut frames = 0;

  while walk.next_frame().unwrap().is_some() {
    frames += 1;
  }

  assert_eq!(frames, 60);
  assert_eq!(walk.waypoints_reached(), 0);
  assert!(walk.walked_tiles() > 0.1 && walk.walked_tiles() < 0.4);
}

#[test]
fn the_shipped_walk_crosses_the_seam_and_reaches_every_waypoint_within_its_time() {
  let route = BenchRoute::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(WALK_ROUTE)).unwrap();
  // The walk the bench makes: stopped by what the bench draws.
  let land = Arc::new(Land::new(meridian(), 1.0));
  let solids = land_solids(&meridian(), Some(&land));
  let mut pilot = BenchPilot::new(route, meridian(), solids, ASPECT, MEAN_TIDE).unwrap();
  let (mut frames, mut furthest_east) = (0, 0.0_f64);

  while let Some(frame) = pilot.next_frame().unwrap() {
    furthest_east = furthest_east.max(frame.figure.unwrap().east_meters);
    frames += 1;
  }

  assert_eq!(frames, 2234);
  assert!(
    furthest_east > 5170.0,
    "the avatar went no further east than {furthest_east} m"
  );
  assert_eq!(
    pilot.summary(),
    "a run of 43.9 tiles that reached 5 of 5 waypoints"
  );
}

#[test]
fn the_shipped_coastal_flight_stays_low_over_the_water_past_a_beach_and_out_to_sea() {
  let world = meridian();
  let sampler = WorldSampler::new(&world).unwrap();
  let route = BenchRoute::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(COAST_ROUTE)).unwrap();
  let mut pilot = BenchPilot::new(route, world.clone(), None, ASPECT, MEAN_TIDE).unwrap();
  let (mut frames, mut nearest_land, mut deepest) = (0_u32, f64::INFINITY, 0.0_f64);

  while let Some(frame) = pilot.next_frame().unwrap() {
    let (x, y) = (
      frame.camera.east_meters / 10.0,
      frame.camera.south_meters / 10.0,
    );
    let bed = sampler.height_at(x, y) * 10.0;

    // Low enough for the sea to fill the picture, and always over water.
    assert_eq!(frame.camera.height_meters, 12.0);
    assert!(bed < 0.0, "over land at {x}, {y}");
    assert!(frame.figure.is_none() && frame.follows.is_none());
    // Nobody swims on a flight, and the water has moved a fixed step a frame.
    assert!(frame.water.rings.is_empty() && frame.water.bubbles.is_empty());
    assert_eq!(
      frame.water.seconds.to_bits(),
      (f64::from(frames) * FIXED_STEP_SECONDS).to_bits()
    );

    // How near the shore is, looking west, where the beach lies for the first legs.
    for reach in 1..40 {
      if sampler.height_at(x - f64::from(reach) * 0.25, y) >= 0.0 {
        nearest_land = nearest_land.min(f64::from(reach) * 2.5);

        break;
      }
    }

    deepest = deepest.min(bed);
    frames += 1;
  }

  // A stone's throw off the beach at its nearest, and out over the deep by the end.
  assert!(nearest_land <= 25.0, "never nearer than {nearest_land} m");
  assert!(
    deepest <= -14.9,
    "the deepest water passed over is {deepest} m"
  );
  // About 1770 m at 120 m/s, in steps of 1/120 s.
  assert!((1700..1900).contains(&frames), "{frames} frames");
}
