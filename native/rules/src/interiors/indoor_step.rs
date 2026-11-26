//! Walking about inside a place. Mirrors `renderer/interiors/indoor-step.js`.

use crate::frame_step::frame_length;
use std::f64::consts::PI;
use world::js_number::{atan2, cos, hypot, min, sin};

/// Walking speed indoors, in meters per second. Same value as `WALK_SPEED`.
pub const WALK_SPEED: f64 = 4.0;

/// Running speed indoors, in meters per second. Same value as `RUN_SPEED`.
pub const RUN_SPEED: f64 = 11.0;

/// How fast the avatar turns to face the way it walks: the share of the way per second.
/// Same value as `TURN_RATE`.
const TURN_RATE: f64 = 12.0;

/// The avatar's walk inside a place: on a flat floor, in meters, stopped by whatever the
/// place says is solid. Each axis is tried on its own, so the avatar slides along
/// whatever it meets.
#[derive(Debug, Clone, PartialEq)]
pub struct IndoorStep {
  /// Where the avatar is along x, in meters.
  pub x: f64,
  /// Where the avatar is along z, in meters.
  pub z: f64,
  /// Which way it faces, in radians about the vertical axis.
  heading: f64,
  /// How fast it moved in the last frame, in meters per second.
  speed: f64,
}

impl Default for IndoorStep {
  fn default() -> Self {
    Self::new()
  }
}

impl IndoorStep {
  /// A walker at the middle of the place, facing away from the door.
  pub fn new() -> Self {
    Self {
      x: 0.0,
      z: 0.0,
      heading: PI,
      speed: 0.0,
    }
  }

  /// Which way the avatar faces, in radians about the vertical axis.
  pub fn heading(&self) -> f64 {
    self.heading
  }

  /// How fast the avatar moved in the last frame, in meters per second.
  pub fn speed(&self) -> f64 {
    self.speed
  }

  /// Puts the avatar at a point, in meters, facing away from the door: on entering a
  /// place or coming back out to one.
  pub fn move_to(&mut self, x: f64, z: f64) {
    self.x = x;
    self.z = z;
    self.heading = PI;
  }

  /// Moves the avatar for a frame that lasted `lasted` seconds, taken as
  /// [`frame_length`] takes it. `intent` is where the player pushes,
  /// as `(x, y)` with `y` forward; `running` picks the speed; `camera_yaw` is the
  /// camera's orbit angle, in radians, which the push is relative to; and `blocked` is
  /// true where the avatar can't stand.
  pub fn update(
    &mut self,
    lasted: f64,
    intent: (f64, f64),
    running: bool,
    camera_yaw: f64,
    blocked: impl Fn(f64, f64) -> bool,
  ) {
    let dt = frame_length(lasted);
    let length = hypot(intent.0, intent.1);
    let speed_before = self.speed;

    self.speed = 0.0;

    if length > 0.0 {
      let dir_x = (-sin(camera_yaw) * intent.1 + cos(camera_yaw) * intent.0) / length;
      let dir_z = (-cos(camera_yaw) * intent.1 - sin(camera_yaw) * intent.0) / length;
      let step = if running { RUN_SPEED } else { WALK_SPEED } * dt;
      let mut moved_x = 0.0;
      let mut moved_z = 0.0;
      let target = atan2(dir_x, dir_z);
      let turn = atan2(sin(target - self.heading), cos(target - self.heading));

      if !blocked(self.x + dir_x * step, self.z) {
        moved_x = dir_x * step;
        self.x += moved_x;
      }

      if !blocked(self.x, self.z + dir_z * step) {
        moved_z = dir_z * step;
        self.z += moved_z;
      }

      // The distance covered over the time it took: the steps taken, not the place now
      // less the place before, which is a small difference of two rounded places and
      // loses most of its digits far from the middle of a large place. In a frame of no
      // length no time passed and nothing moved, which measures no speed: it stays what
      // it was.
      self.speed = if dt > 0.0 {
        hypot(moved_x, moved_z) / dt
      } else {
        speed_before
      };
      self.heading += turn * min(1.0, dt * TURN_RATE);
    }
  }
}
