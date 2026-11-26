//! A camera's progress along a route.

use crate::frame_budget::FrameBudget;
use render::Camera;

use super::route::{Route, leg_length};

/// The frame rate a bench flight is flown at: that of the built-in panel, which the plan
/// asks for. A route's frames are the same whatever line its times are then held to.
const FRAMES_PER_SECOND: f64 = FrameBudget::BUILT_IN_PANEL_HERTZ;

/// How much time each frame of a bench flight stands for, in seconds. Fixed, not measured, so
/// every run of a route draws exactly the same frames however fast the machine is.
pub const FIXED_STEP_SECONDS: f64 = 1.0 / FRAMES_PER_SECOND;

/// A flight along a [`Route`], one fixed step per frame.
#[derive(Debug, Clone, PartialEq)]
pub struct RouteFlight {
  /// The route being flown.
  route: Route,
  /// Side of one tile, in meters.
  tile_meters: f64,
  /// How many frames have been handed out: a whole number, kept as a double because every
  /// use of it is arithmetic with doubles.
  frames_flown: f64,
}

impl RouteFlight {
  /// A flight at the start of `route`, over a world whose tiles are `tile_meters` on a side.
  #[must_use]
  pub fn new(route: Route, tile_meters: f64) -> Self {
    Self {
      route,
      tile_meters,
      frames_flown: 0.0,
    }
  }

  /// The route being flown.
  #[must_use]
  pub fn route(&self) -> &Route {
    &self.route
  }

  /// Steps from the route's start to its end: its length over the distance of one step,
  /// rounded up. A whole number.
  fn steps(&self) -> f64 {
    let seconds = self.route.length_tiles() * self.tile_meters / self.route.speed_meters_per_second;

    (seconds * FRAMES_PER_SECOND).ceil()
  }

  /// How many frames the whole flight takes: one per step, and one more for the frame at the
  /// start.
  #[must_use]
  pub fn frame_count(&self) -> u64 {
    // A route's length and speed are finite and above zero, so this is a small whole number;
    // the cast saturates if it ever is not.
    #[expect(
      clippy::cast_possible_truncation,
      clippy::cast_sign_loss,
      reason = "a positive whole number of frames; saturating is the right answer otherwise"
    )]
    let frames = (self.steps() + 1.0) as u64;

    frames
  }

  /// The camera for the flight's present place: on the route, at the route's height, facing
  /// along the leg it is on. The position is not wrapped; a leg that leaves the map carries on
  /// beyond its edge.
  fn camera(&self) -> Camera {
    // Frame k is k steps along. Worked out from k each time, not added up frame by frame, so
    // rounding cannot build up over a long flight.
    let mut remaining =
      self.frames_flown * self.route.speed_meters_per_second / FRAMES_PER_SECOND / self.tile_meters;
    let mut place = ([0.0, 0.0], 0.0);

    for pair in self.route.waypoints_tiles.windows(2) {
      let ([ax, ay], [bx, by]) = (pair[0], pair[1]);
      let length = leg_length(pair[0], pair[1]);
      // How far along this leg, 0 at its start and 1 at its end. The last leg holds the
      // flight at its end once the route is finished.
      let along = (remaining / length).min(1.0);

      // Yaw is a compass bearing: 0 north (toward smaller y), a quarter turn east.
      place = (
        [ax + (bx - ax) * along, ay + (by - ay) * along],
        (bx - ax).atan2(ay - by),
      );

      if remaining <= length {
        break;
      }

      remaining -= length;
    }

    let ([x, y], yaw) = place;

    Camera::new(
      x * self.tile_meters,
      self.route.height_meters,
      y * self.tile_meters,
      yaw,
      self.route.pitch_degrees.to_radians(),
    )
  }

  /// How long the flight has lasted when the next frame is handed out, in seconds: the
  /// frames flown, a fixed step each. The water has been moving that long.
  #[must_use]
  pub fn seconds(&self) -> f64 {
    self.frames_flown * FIXED_STEP_SECONDS
  }

  /// The camera for the next frame, moving the flight on by one step, or `None` once the
  /// frame at the route's end has been handed out. A whole flight hands out exactly
  /// [`RouteFlight::frame_count`] cameras: the first at the route's start, the last at its end.
  pub fn next_camera(&mut self) -> Option<Camera> {
    if self.frames_flown > self.steps() {
      return None;
    }

    let camera = self.camera();

    self.frames_flown += 1.0;

    Some(camera)
  }
}
