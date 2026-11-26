//! The rings and bubbles of a frame, placed for the GPU.

use render::{BubbleInstance, Camera, RingInstance, narrow};
use rules::{ShownBubble, ShownRing};

/// Meridian's width and depth, in meters.
const MAP: (f64, f64) = (5120.0, 5120.0);

/// A camera at a place on the map, in meters east and south, 20 m up.
fn camera_at(east: f64, south: f64) -> Camera {
  Camera::new(east, 20.0, south, 0.0, 0.0)
}

/// A ring at a place, 1.5 m in radius, glowing as given.
fn ring(x: f64, z: f64, glow: f64) -> ShownRing {
  ShownRing {
    x,
    z,
    radius: 1.5,
    glow,
  }
}

#[test]
fn a_ring_is_placed_relative_to_the_camera_and_its_height_left_to_the_surface() {
  let shown = RingInstance::shown(
    &[ring(1010.0, 2030.0, 0.25)],
    &camera_at(1000.0, 2000.0),
    MAP,
  );

  assert_eq!(shown.len(), 1);
  // East and south only: the shader sets every corner on the sea's surface where it is.
  assert_eq!(shown[0].center, [narrow(10.0), narrow(30.0)]);
  assert_eq!(shown[0].radius, 1.5);
  assert_eq!(shown[0].glow, 0.25);
}

#[test]
fn a_ring_that_has_faded_or_has_no_size_is_left_out() {
  let spent = ring(0.0, 0.0, 0.0);
  let mut no_size = ring(0.0, 0.0, 0.2);

  no_size.radius = 0.0;

  let shown = RingInstance::shown(
    &[spent, ring(5.0, 5.0, 0.1), no_size, ring(6.0, 6.0, 0.3)],
    &camera_at(0.0, 0.0),
    MAP,
  );

  assert_eq!(shown.len(), 2);
  assert_eq!((shown[0].glow, shown[1].glow), (0.1, 0.3));
}

#[test]
fn rings_and_bubbles_are_drawn_at_their_copies_nearest_the_camera_over_a_seam() {
  // The avatar swam east and south off the map and its marks are a little beyond both
  // edges; the camera has been brought back onto the map, just inside its north-west
  // corner, so the marks' own numbers are a whole map away from it each way.
  let camera = camera_at(4.0, 3.0);
  let rings = RingInstance::shown(&[ring(5122.0, 5121.0, 0.2)], &camera, MAP);
  let bubbles = BubbleInstance::shown(
    &[ShownBubble {
      x: 5122.0,
      y: -2.5,
      z: 5121.0,
      radius: 0.04,
    }],
    &camera,
    MAP,
  );

  assert_eq!(rings[0].center, [-2.0, -2.0]);
  assert_eq!(bubbles[0].center, [-2.0, -2.5, -2.0]);
  assert_eq!(bubbles[0].radius, 0.04);

  // Several laps round the map make no difference.
  let far = RingInstance::shown(
    &[ring(5122.0 + 3.0 * 5120.0, 5121.0 - 2.0 * 5120.0, 0.2)],
    &camera,
    MAP,
  );

  assert_eq!(far[0].center, rings[0].center);

  // Each axis wraps by its own side of the map.
  let oblong = (5120.0, 1000.0);
  let on_oblong = RingInstance::shown(&[ring(5122.0, 1001.0, 0.2)], &camera, oblong);

  assert_eq!(on_oblong[0].center, [-2.0, -2.0]);
}

#[test]
fn a_bubble_that_is_not_in_the_water_is_left_out() {
  let bubble = |radius| ShownBubble {
    x: 1.0,
    y: -1.0,
    z: 1.0,
    radius,
  };
  let shown = BubbleInstance::shown(
    &[bubble(0.0), bubble(0.03), bubble(0.0)],
    &camera_at(0.0, 0.0),
    MAP,
  );

  assert_eq!(shown.len(), 1);
  assert_eq!(shown[0].radius, 0.03);
}
