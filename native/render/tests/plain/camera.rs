//! The camera's directions, its movement and what it sees.

use std::f64::consts::{FRAC_PI_2, PI};

use render::{Camera, Frustum};

/// How far a direction's parts may be from their exact values: the sine and cosine of a
/// quarter turn are within 1e-16 of 0 and 1.
const DIRECTION_TOLERANCE: f64 = 1e-12;

/// Width over height of the display this is built on, 3456 by 2234.
const ASPECT: f64 = 3456.0 / 2234.0;

/// Requires two directions to agree part by part.
fn assert_direction(found: [f64; 3], expected: [f64; 3]) {
  for (a, b) in found.iter().zip(expected) {
    assert!(
      (a - b).abs() < DIRECTION_TOLERANCE,
      "{found:?} is not {expected:?}"
    );
  }
}

/// A box of the given half-size centred on a point, as its low and high corners.
fn box_at(center: [f64; 3], half: f64) -> ([f64; 3], [f64; 3]) {
  (
    center.map(|part| part - half),
    center.map(|part| part + half),
  )
}

#[test]
fn yaw_is_a_compass_bearing_and_pitch_tilts_up() {
  let north = Camera::new(0.0, 0.0, 0.0, 0.0, 0.0);
  let east = Camera::new(0.0, 0.0, 0.0, FRAC_PI_2, 0.0);
  let south = Camera::new(0.0, 0.0, 0.0, PI, 0.0);
  let up = Camera::new(0.0, 0.0, 0.0, 0.0, 0.5);

  // x is east, y is up, z is south.
  assert_direction(north.forward(), [0.0, 0.0, -1.0]);
  assert_direction(north.right(), [1.0, 0.0, 0.0]);
  assert_direction(east.forward(), [1.0, 0.0, 0.0]);
  assert_direction(east.right(), [0.0, 0.0, 1.0]);
  assert_direction(south.forward(), [0.0, 0.0, 1.0]);
  assert_direction(up.forward(), [0.0, 0.5_f64.sin(), -(0.5_f64.cos())]);
}

#[test]
fn the_view_never_tilts_past_89_degrees() {
  let steepest = Camera::STEEPEST_PITCH_DEGREES.to_radians();
  let mut camera = Camera::new(0.0, 0.0, 0.0, 0.0, 5.0);

  assert_eq!(camera.pitch().to_bits(), steepest.to_bits());

  camera.turn(0.25, -100.0);

  assert_eq!(camera.pitch().to_bits(), (-steepest).to_bits());
  assert_eq!(camera.yaw().to_bits(), 0.25_f64.to_bits());
}

#[test]
fn flying_forward_follows_the_view_and_sideways_stays_level() {
  let mut camera = Camera::new(100.0, 50.0, 200.0, FRAC_PI_2, 0.0);

  camera.fly(10.0, 0.0, 0.0);
  assert_direction(
    [
      camera.east_meters,
      camera.height_meters,
      camera.south_meters,
    ],
    [110.0, 50.0, 200.0],
  );

  camera.fly(0.0, 4.0, 3.0);
  assert_direction(
    [
      camera.east_meters,
      camera.height_meters,
      camera.south_meters,
    ],
    [110.0, 53.0, 204.0],
  );

  let mut climbing = Camera::new(0.0, 0.0, 0.0, 0.0, FRAC_PI_2 / 3.0);

  climbing.fly(2.0, 0.0, 0.0);
  assert!((climbing.height_meters - 1.0).abs() < DIRECTION_TOLERANCE);
}

#[test]
fn flying_off_an_edge_comes_back_on_the_other_side() {
  let mut camera = Camera::new(5115.0, 80.0, 3.0, 0.0, 0.0);

  camera.fly(10.0, 10.0, 0.0);
  camera.wrap_into(5120.0, 5120.0);

  assert_direction(
    [
      camera.east_meters,
      camera.height_meters,
      camera.south_meters,
    ],
    [5.0, 80.0, 5113.0],
  );
}

#[test]
fn the_camera_sees_what_is_ahead_and_not_what_is_behind_or_far_to_the_side() {
  // Looking north from 100 m up. Boxes are placed relative to the camera's place on the map.
  let camera = Camera::new(2000.0, 100.0, 3000.0, 0.0, 0.0);
  let frustum = Frustum::new(&camera, ASPECT);
  let sees = |center| {
    let (low, high) = box_at(center, 10.0);

    frustum.intersects_box(low, high)
  };

  assert!(sees([0.0, 100.0, -500.0]), "straight ahead");
  assert!(
    sees([0.0, 100.0, -100_000.0]),
    "ahead and very far: there is no far limit"
  );
  assert!(!sees([0.0, 100.0, 500.0]), "behind");
  assert!(!sees([2000.0, 100.0, -500.0]), "far to the right");
  assert!(!sees([-2000.0, 100.0, -500.0]), "far to the left");
  assert!(!sees([0.0, 1500.0, -500.0]), "far above");
  // Half the vertical field is 22.5 degrees: at 500 m ahead the view is 207 m above and below.
  assert!(sees([0.0, 290.0, -500.0]), "just inside the top");
  assert!(!sees([0.0, 330.0, -500.0]), "just outside the top");
}

#[test]
fn a_box_the_camera_is_inside_is_seen_and_turning_round_swaps_ahead_and_behind() {
  let camera = Camera::new(0.0, 100.0, 0.0, PI, 0.0);
  let frustum = Frustum::new(&camera, ASPECT);

  assert!(frustum.intersects_box([-160.0, 0.0, -160.0], [160.0, 200.0, 160.0]));
  assert!(frustum.intersects_box([-10.0, 90.0, 490.0], [10.0, 110.0, 510.0]));
  assert!(!frustum.intersects_box([-10.0, 90.0, -510.0], [10.0, 110.0, -490.0]));
}

#[test]
fn what_is_seen_does_not_depend_on_where_on_the_map_the_camera_is() {
  let here = Frustum::new(&Camera::new(12.5, 60.0, 4000.0, 1.0, -0.3), ASPECT);
  let laps_away = Frustum::new(&Camera::new(512_012.5, 60.0, -98_000.0, 1.0, -0.3), ASPECT);

  assert_eq!(here, laps_away);
}

#[test]
fn a_camera_aimed_at_a_point_looks_straight_at_it() {
  // From south-west of the target and above it, looking north-east and down.
  let camera = Camera::looking_at([100.0, 50.0, 200.0], [130.0, 20.0, 170.0]);
  let length = (30.0_f64 * 30.0 * 3.0).sqrt();

  assert_direction(
    camera.forward(),
    [30.0 / length, -30.0 / length, -30.0 / length],
  );
  assert!((camera.yaw() - PI / 4.0).abs() < DIRECTION_TOLERANCE);
  assert_eq!(camera.east_meters.to_bits(), 100.0_f64.to_bits());
  assert_eq!(camera.height_meters.to_bits(), 50.0_f64.to_bits());
  assert_eq!(camera.south_meters.to_bits(), 200.0_f64.to_bits());
}

#[test]
fn a_camera_aimed_straight_down_or_at_itself_still_has_a_view() {
  let down = Camera::looking_at([0.0, 80.0, 0.0], [0.0, 0.0, 0.0]);
  let nowhere = Camera::looking_at([5.0, 5.0, 5.0], [5.0, 5.0, 5.0]);

  // Straight down is brought back to the steepest the camera tilts.
  assert!((down.pitch() + Camera::STEEPEST_PITCH_DEGREES.to_radians()).abs() < DIRECTION_TOLERANCE);
  assert_direction(nowhere.forward(), [0.0, 0.0, -1.0]);
}

#[test]
fn a_picture_narrower_than_three_by_two_keeps_its_width_and_shows_more_top_to_bottom() {
  let tangent_to_degrees = |tangent: f64| 2.0 * tangent.atan().to_degrees();
  // The M3 Max's own screen, 16:9 and a wide one: 45 degrees tall, as they always were.
  for aspect in [3456.0 / 2234.0, 16.0 / 9.0, 21.0 / 9.0] {
    let (_, up_and_down) = Camera::half_extents(aspect);

    assert!(
      (tangent_to_degrees(up_and_down) - 45.0).abs() < 1e-9,
      "{aspect}"
    );
    assert!((Camera::field_of_view_radians(aspect).to_degrees() - 45.0).abs() < 1e-9);
  }

  // A screen 16 by 18, as tall as it is wide near enough: as wide as a 3:2 one, 64
  // degrees across, where 45 degrees tall made it 41.
  let (_, three_by_two) = Camera::half_extents(1.5);
  let (across, up_and_down) = Camera::half_extents(16.0 / 18.0);

  assert!((tangent_to_degrees(across) - tangent_to_degrees(three_by_two * 1.5)).abs() < 1e-9);
  assert!(tangent_to_degrees(across) > 63.0 && tangent_to_degrees(across) < 64.0);
  assert!(
    (Camera::field_of_view_radians(16.0 / 18.0) - 2.0 * up_and_down.atan()).abs() < 1e-12,
    "the projection and the extents agree"
  );
  // A picture taller than wide is opened no more than a quarter turn top to bottom.
  assert!(Camera::field_of_view_radians(0.25).to_degrees() <= 90.0 + 1e-9);
}
