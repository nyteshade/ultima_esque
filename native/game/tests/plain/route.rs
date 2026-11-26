//! Reading route files, the committed one included.

use std::path::Path;

use game::{BOOST_METERS_PER_SECOND, GameError, Route};

/// The committed bench route, from this crate's folder (`native/game`).
const ACROSS_THE_MAP: &str = "../bench/routes/across-the-map.json";

/// Meridian's width and height, in tiles.
const MAP_TILES: f64 = 512.0;

/// A route file's text with one entry replaced.
fn route_with(entry: &str, value: &str) -> String {
  let entries = [
    ("description", "\"a test\""),
    ("speedMetersPerSecond", "400"),
    ("heightMeters", "160"),
    ("pitchDegrees", "-12"),
    ("waypointsTiles", "[[0, 0], [3, 4], [3, 10]]"),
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

#[test]
fn a_route_reads_its_speed_height_pitch_and_waypoints() {
  let route = Route::parse(&route_with("", "")).unwrap();

  assert_eq!(route.description, "a test");
  assert_eq!(route.speed_meters_per_second.to_bits(), 400.0_f64.to_bits());
  assert_eq!(route.height_meters.to_bits(), 160.0_f64.to_bits());
  assert_eq!(route.pitch_degrees.to_bits(), (-12.0_f64).to_bits());
  assert_eq!(
    route.waypoints_tiles,
    vec![[0.0, 0.0], [3.0, 4.0], [3.0, 10.0]]
  );
  // A 3-4-5 leg and a leg of 6.
  assert_eq!(route.length_tiles().to_bits(), 11.0_f64.to_bits());
}

#[test]
fn a_route_that_cannot_be_flown_is_refused_saying_why() {
  let refused = [
    (
      route_with("speedMetersPerSecond", "0"),
      "speedMetersPerSecond is 0",
    ),
    (
      route_with("speedMetersPerSecond", "-5"),
      "speedMetersPerSecond is -5",
    ),
    (route_with("pitchDegrees", "-90"), "pitchDegrees is -90"),
    (
      route_with("waypointsTiles", "[[1, 2]]"),
      "1 waypoints, expected at least 2",
    ),
    (route_with("waypointsTiles", "[]"), "0 waypoints"),
    (
      route_with("waypointsTiles", "[[1, 2], [1, 2], [5, 5]]"),
      "waypoint 1,2 twice in a row",
    ),
    (
      route_with("waypointsTiles", "[[1, 2], [3]]"),
      "expected an array of length 2",
    ),
    (
      route_with("heightMeters", "\"high\""),
      "invalid type: string",
    ),
    ("{\"description\": \"no more\"}".to_owned(), "missing field"),
    (
      route_with("description", "\"x\", \"loops\": 3"),
      "unknown field `loops`",
    ),
    ("not json".to_owned(), "expected"),
  ];
  let mut checked = 0;

  for (text, expected) in refused {
    let message = Route::parse(&text).unwrap_err();

    assert!(message.contains(expected), "{text}: {message}");
    checked += 1;
  }

  assert_eq!(checked, 11);
}

#[test]
fn a_missing_route_file_and_a_bad_one_are_refused_naming_the_file() {
  let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
  let missing = Route::load(&folder.join("no-such-route.json")).unwrap_err();
  let not_a_route = Route::load(&folder.join("Cargo.toml")).unwrap_err();

  assert!(matches!(missing, GameError::ReadRoute { .. }));
  assert!(missing.to_string().contains("no-such-route.json"));
  assert!(matches!(not_a_route, GameError::Route { .. }));
  assert!(
    not_a_route
      .to_string()
      .contains("Cargo.toml is not a route")
  );
}

#[test]
fn the_committed_route_flies_at_boost_speed_across_the_whole_map_and_over_both_seams() {
  let route = Route::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join(ACROSS_THE_MAP)).unwrap();
  let [start_x, start_y] = route.waypoints_tiles[0];
  let [end_x, end_y] = route.waypoints_tiles[route.waypoints_tiles.len() - 1];

  assert_eq!(
    route.speed_meters_per_second.to_bits(),
    BOOST_METERS_PER_SECOND.to_bits()
  );
  // It starts on the map and ends beyond its east and south edges, more than a whole map
  // away on both axes: every column and every row of the map passes under it.
  assert!((0.0..MAP_TILES).contains(&start_x) && (0.0..MAP_TILES).contains(&start_y));
  assert!(end_x > MAP_TILES && end_y > MAP_TILES);
  assert!(end_x - start_x >= MAP_TILES && end_y - start_y >= MAP_TILES);
  // The mountains reach 96 m; the flight stays above them.
  assert!(route.height_meters > 96.0);
}
