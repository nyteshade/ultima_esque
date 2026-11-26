//! Flying a route frame by frame.

use std::f64::consts::FRAC_PI_2;

use game::{FIXED_STEP_SECONDS, Route, RouteFlight};
use render::Camera;

/// Side of a Meridian tile, in meters.
const TILE_METERS: f64 = 10.0;

/// How far a position may be from its exact value, in meters: a few hundred additions of a
/// step of a few meters, each within 1e-15 of its size.
const POSITION_TOLERANCE: f64 = 1e-9;

/// A route east for 100 tiles and then south for 50, at 400 m/s, 160 m up, looking 12 degrees
/// down.
fn route() -> Route {
  Route::parse(
    "{\"description\": \"east then south\", \"speedMetersPerSecond\": 400, \
     \"heightMeters\": 160, \"pitchDegrees\": -12, \
     \"waypointsTiles\": [[500, 20], [600, 20], [600, 70]]}",
  )
  .unwrap()
}

/// Every camera of a whole flight.
fn whole_flight() -> Vec<Camera> {
  let mut flight = RouteFlight::new(route(), TILE_METERS);

  std::iter::from_fn(|| flight.next_camera()).collect()
}

#[test]
fn one_step_is_one_frame_at_120_frames_a_second() {
  let cameras = whole_flight();

  assert_eq!(FIXED_STEP_SECONDS.to_bits(), (1.0_f64 / 120.0).to_bits());
  // 400 m/s over 120 frames a second is 3.33 m a frame.
  assert!(
    (cameras[1].east_meters - cameras[0].east_meters - 400.0 / 120.0).abs() < POSITION_TOLERANCE
  );
}

#[test]
fn a_flight_starts_at_the_first_waypoint_and_ends_exactly_at_the_last() {
  let cameras = whole_flight();
  let flight = RouteFlight::new(route(), TILE_METERS);
  let first = cameras[0];
  let last = cameras[cameras.len() - 1];

  // 1500 m at 3.33 m a frame is 450 steps, and the frame at the start makes 451.
  assert_eq!(flight.frame_count(), 451);
  assert_eq!(cameras.len(), 451);
  assert_eq!(first.east_meters.to_bits(), 5000.0_f64.to_bits());
  assert_eq!(first.south_meters.to_bits(), 200.0_f64.to_bits());
  assert_eq!(last.east_meters.to_bits(), 6000.0_f64.to_bits());
  assert!((last.south_meters - 700.0).abs() < POSITION_TOLERANCE);
}

#[test]
fn the_view_faces_along_each_leg_at_the_routes_height_and_pitch() {
  let cameras = whole_flight();
  let on_first_leg = cameras[100];
  let on_second_leg = cameras[400];

  // East is a quarter turn clockwise from north; south is half a turn.
  assert!((on_first_leg.yaw() - FRAC_PI_2).abs() < POSITION_TOLERANCE);
  assert!((on_second_leg.yaw() - 2.0 * FRAC_PI_2).abs() < POSITION_TOLERANCE);
  assert!(on_second_leg.south_meters > 200.0);
  assert!((on_second_leg.east_meters - 6000.0).abs() < POSITION_TOLERANCE);

  for camera in &cameras {
    assert_eq!(camera.height_meters.to_bits(), 160.0_f64.to_bits());
    assert_eq!(camera.pitch().to_bits(), (-12.0_f64).to_radians().to_bits());
  }
}

#[test]
fn a_leg_that_leaves_the_map_carries_on_and_wraps_to_the_other_side() {
  let cameras = whole_flight();
  let mut beyond = cameras[300];

  // The map is 5120 m wide; the route runs to 6000 m.
  assert!(beyond.east_meters > 5120.0);

  let unwrapped = beyond.east_meters;

  beyond.wrap_into(5120.0, 5120.0);

  assert!((beyond.east_meters - (unwrapped - 5120.0)).abs() < POSITION_TOLERANCE);
  assert!((0.0..5120.0).contains(&beyond.east_meters));
}

#[test]
fn two_flights_of_one_route_draw_the_same_frames() {
  assert_eq!(whole_flight(), whole_flight());
}

#[test]
fn the_water_has_moved_one_fixed_step_for_every_frame_flown() {
  let mut flight = RouteFlight::new(route(), TILE_METERS);

  assert_eq!(flight.seconds().to_bits(), 0.0_f64.to_bits());

  for frame in 1..=240 {
    flight.next_camera().unwrap();
    assert_eq!(
      flight.seconds().to_bits(),
      (f64::from(frame) * FIXED_STEP_SECONDS).to_bits()
    );
  }
}
