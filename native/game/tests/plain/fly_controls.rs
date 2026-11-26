//! Keys and mouse turned into flight.

use game::{BOOST_METERS_PER_SECOND, FlyControls, FlyKey};
use render::Camera;

/// How far a position may be from its exact value, in meters.
const POSITION_TOLERANCE: f64 = 1e-9;

/// A camera at the origin 100 m up, looking level and north.
fn camera() -> Camera {
  Camera::new(0.0, 100.0, 0.0, 0.0, 0.0)
}

#[test]
fn w_flies_along_the_view_at_five_tiles_a_second_and_shift_boosts_it() {
  let mut controls = FlyControls::default();
  let mut plain = camera();
  let mut boosted = camera();

  controls.set(FlyKey::Forward, true);
  controls.apply(&mut plain, 0.1);
  controls.set(FlyKey::Boost, true);
  controls.apply(&mut boosted, 0.1);

  // North is toward smaller south_meters. 50 m/s for a tenth of a second is 5 m.
  assert!((plain.south_meters + 5.0).abs() < POSITION_TOLERANCE);
  assert!((boosted.south_meters + BOOST_METERS_PER_SECOND * 0.1).abs() < POSITION_TOLERANCE);
  assert_eq!(BOOST_METERS_PER_SECOND.to_bits(), 400.0_f64.to_bits());
}

#[test]
fn each_key_moves_its_own_way_and_opposite_keys_cancel() {
  let moves = [
    (FlyKey::Back, [0.0, 0.0, 5.0]),
    (FlyKey::Left, [-5.0, 0.0, 0.0]),
    (FlyKey::Right, [5.0, 0.0, 0.0]),
    (FlyKey::Up, [0.0, 5.0, 0.0]),
    (FlyKey::Down, [0.0, -5.0, 0.0]),
  ];

  for (key, [east, up, south]) in moves {
    let mut controls = FlyControls::default();
    let mut moved = camera();

    controls.set(key, true);
    controls.apply(&mut moved, 0.1);

    assert!(
      (moved.east_meters - east).abs() < POSITION_TOLERANCE,
      "{key:?}"
    );
    assert!(
      (moved.height_meters - 100.0 - up).abs() < POSITION_TOLERANCE,
      "{key:?}"
    );
    assert!(
      (moved.south_meters - south).abs() < POSITION_TOLERANCE,
      "{key:?}"
    );
  }

  let mut controls = FlyControls::default();
  let mut still = camera();

  controls.set(FlyKey::Left, true);
  controls.set(FlyKey::Right, true);
  controls.apply(&mut still, 0.1);

  assert_eq!(still, camera());
}

#[test]
fn a_key_let_go_stops_and_losing_the_keyboard_lets_go_of_every_key() {
  let mut controls = FlyControls::default();
  let mut moved = camera();

  controls.set(FlyKey::Forward, true);
  controls.set(FlyKey::Forward, false);
  controls.set(FlyKey::Up, true);
  controls.set(FlyKey::Boost, true);
  controls.release_all();
  controls.apply(&mut moved, 0.1);

  assert_eq!(moved, camera());
}

#[test]
fn the_mouse_turns_right_and_tilts_down_and_its_motion_is_used_once() {
  let mut controls = FlyControls::default();
  let mut turned = camera();

  controls.mouse_moved(60.0, 0.0);
  controls.mouse_moved(40.0, 50.0);
  controls.apply(&mut turned, 0.0);

  // 100 units to the right at 0.005 radians a unit; 50 units down at 0.004.
  assert!((turned.yaw() - 0.5).abs() < POSITION_TOLERANCE);
  assert!((turned.pitch() + 0.2).abs() < POSITION_TOLERANCE);

  let after = turned;

  controls.apply(&mut turned, 0.0);

  assert_eq!(turned, after);
}

#[test]
fn a_frame_after_a_long_stall_flies_a_tenth_of_a_second_and_no_more() {
  let mut controls = FlyControls::default();
  let mut stalled = camera();
  let mut backwards = camera();

  controls.set(FlyKey::Forward, true);
  controls.apply(&mut stalled, 30.0);
  controls.apply(&mut backwards, -1.0);

  assert!((stalled.south_meters + 5.0).abs() < POSITION_TOLERANCE);
  assert_eq!(backwards, camera());
}
