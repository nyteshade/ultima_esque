//! One frame of the camera following the avatar. Mirrors `update` in
//! `renderer/camera.js`, figure for figure and in its order of operations.

use world::WorldSampler;
use world::js_number::{cos, exp, max, min, sin};

use super::camera_rig::{
  CameraRig, FIRST_PERSON_PITCH, MAX_PITCH, MIN_DISTANCE, MIN_PITCH, ZOOM_FAR_TILES,
};
use super::camera_view::CameraView;
use super::look::Look;
use crate::frame_step::frame_length;

/// How far the camera orbits per pixel of drag, in radians. Same value as
/// `look.dx * 0.005`.
const YAW_PER_PIXEL: f64 = 0.005;
/// How far the camera rises per pixel of drag, in radians. Same value as
/// `look.dy * 0.004`.
const PITCH_PER_PIXEL: f64 = 0.004;
/// How fast a scroll zooms: the distance is multiplied by e to the scroll times this.
/// Same value as `look.wheel * 0.0012`.
const ZOOM_PER_SCROLL: f64 = 0.0012;
/// How quickly the camera closes on the distance it is zooming to, per second. Same
/// value as `dt * 6`.
const ZOOM_RATE: f64 = 6.0;
/// How quickly what the camera looks at catches up with the avatar, per second. Same
/// value as `dt * 10`.
const FOLLOW_RATE: f64 = 10.0;
/// How far below the surface the avatar's eyes must be before the camera may follow it
/// under, in meters. Same value as `seaLevel * ts - 0.3`.
const UNDER_BY: f64 = 0.3;
/// The lowest the camera may be above the ground, or above the sea, under it, in meters:
/// enough that neither is cut away in front of the lens. Same value as `CLEARANCE` in
/// camera.js.
const CLEARANCE: f64 = 1.2;
/// Places along the line of sight where the ground is looked for. Same value as
/// `steps = 24`.
const SIGHT_STEPS: u32 = 24;
/// How much higher the camera is tried each time the ground blocks its line of sight, in
/// radians. Same value as `PITCH_STEP` in camera.js.
const PITCH_STEP: f64 = 0.04;
/// The nearest the camera is drawn in when even the highest line is blocked, in meters.
/// Same value as `Math.max(2, …)`.
const NEAREST_BLOCKED: f64 = 2.0;
/// How quickly the camera takes up the lift it needs, per second. Same value as `dt * 8`.
const LIFT_RATE: f64 = 8.0;
/// Following a diver, the camera never sits within the second of these of a point the
/// first above the surface, in meters; it is put the third below instead. Same values as
/// `Math.abs(camera.position.y - seaLevel * ts - 0.4) < 1.1` and `seaLevel * ts - 0.7`.
const SURFACE_BAND_ABOVE: f64 = 0.4;
/// See [`SURFACE_BAND_ABOVE`].
const SURFACE_BAND_HALF: f64 = 1.1;
/// See [`SURFACE_BAND_ABOVE`].
const HELD_UNDER: f64 = 0.7;
/// How much a meter of ground covered since the last frame counts toward a full step of
/// the first-person bob, how fast the bob runs, how high it lifts the eyes, in meters,
/// and how much a meter covered counts toward its full height. Same values as
/// `Math.min(1, d * 8) * dt * 9`, `0.035` and `Math.min(1, d * 20)`.
const BOB_PER_METER: f64 = 8.0;
/// See [`BOB_PER_METER`].
const BOB_RATE: f64 = 9.0;
/// See [`BOB_PER_METER`].
const BOB_HEIGHT: f64 = 0.035;
/// See [`BOB_PER_METER`].
const BOB_FULL_PER_METER: f64 = 20.0;

/// The distance between two points. Mirrors `Vector3.distanceTo` in three.js.
fn distance([ax, ay, az]: [f64; 3], [bx, by, bz]: [f64; 3]) -> f64 {
  let (dx, dy, dz) = (ax - bx, ay - by, az - bz);

  (dx * dx + dy * dy + dz * dz).sqrt()
}

impl CameraRig {
  /// The drag to the right, in pixels, that orbits the camera by `turn` radians (its `yaw`
  /// grows by that much). The browser version only ever orbits by a drag; something that
  /// steers the camera for itself, such as a bench's walk, asks here for the drag to give.
  #[must_use]
  pub fn drag_to_orbit(turn: f64) -> f64 {
    -turn / YAW_PER_PIXEL
  }

  /// True while the avatar is under the sea, when the camera may follow it down.
  fn submerged(&self) -> bool {
    self.focus[1] < self.sea_level * self.tile_meters - UNDER_BY
  }

  /// Lowest height the line of sight may pass at over a point, in meters, over ground
  /// whose height is `ground` (in meters). Only the ground is in its way. The sea is not:
  /// the line starts at the avatar's eyes and rises from there, so it never meets a
  /// surface the eyes are above, and the eyes of someone swimming or wading are nearer the
  /// surface than the camera may sit. Held to the camera's clearance over the sea, the line
  /// was "blocked" from its first step and the camera driven overhead. The sea still sets
  /// how low the camera sits ([`CameraRig::clearance_over`]). `sightClearanceAt` in
  /// camera.js.
  fn sight_clearance_over(&self, ground: f64) -> f64 {
    ground + CLEARANCE
  }

  /// Lowest height the camera itself may be at over a point, in meters, over ground whose
  /// height is `ground`: clear of the ground, and of the sea unless it is following a
  /// diver.
  fn clearance_over(&self, ground: f64) -> f64 {
    let sea = if self.submerged() {
      f64::NEG_INFINITY
    } else {
      self.sea_level
    };

    max(sea * self.tile_meters, ground) + CLEARANCE
  }

  /// Walks the line from the focus toward the camera and finds where the ground blocks it:
  /// the distance to the last clear sample, or `length` if the whole line is clear.
  /// `ground` gives the height of the ground at a point, in meters east and south.
  fn blocked_along(&self, ground: impl Fn(f64, f64) -> f64, at_pitch: f64, length: f64) -> f64 {
    let dir_x = sin(self.yaw) * cos(at_pitch);
    let dir_y = sin(at_pitch);
    let dir_z = cos(self.yaw) * cos(at_pitch);
    let [fx, fy, fz] = self.focus;
    let steps = f64::from(SIGHT_STEPS);

    for step in 1..=SIGHT_STEPS {
      let along = length * f64::from(step) / steps;

      if fy + dir_y * along
        < self.sight_clearance_over(ground(fx + dir_x * along, fz + dir_z * along))
      {
        return length * f64::from(step - 1) / steps;
      }
    }

    length
  }

  /// Advances the camera by `dt` seconds and says where it is and what it looks at.
  ///
  /// `look` is the pointer's drag and scroll since the last frame and `target` the point
  /// to follow, in meters: the avatar's eyes. `sampler` is the world's.
  ///
  /// In third person dragging orbits and scrolling zooms; the camera follows smoothly and
  /// keeps clear of the terrain, rising or drawing in instead of going through a hill. In
  /// first person the camera is at the target, bobbing a little as it moves. The answer
  /// goes through `Math.sin`, `Math.cos` and `Math.exp` in the JavaScript, so it can
  /// differ from it in the last places.
  pub fn update(
    &mut self,
    sampler: &WorldSampler<'_>,
    dt: f64,
    look: &Look,
    target: [f64; 3],
  ) -> CameraView {
    let ts = self.tile_meters;

    self.update_over(dt, look, target, |x, z| {
      sampler.height_at(x / ts, z / ts) * ts
    })
  }

  /// The same frame as [`CameraRig::update`], over ground whose height at a point, in
  /// meters east and south, is `ground`: a dungeon level's floor, which is not the ground
  /// the world's grids hold, is walked under with this.
  pub fn update_over(
    &mut self,
    dt: f64,
    look: &Look,
    target: [f64; 3],
    ground: impl Fn(f64, f64) -> f64,
  ) -> CameraView {
    let dt = frame_length(dt);
    let lowest = if self.first_person {
      -FIRST_PERSON_PITCH
    } else {
      MIN_PITCH
    };

    self.yaw -= look.dx * YAW_PER_PIXEL;
    self.pitch = min(
      MAX_PITCH,
      max(lowest, self.pitch + look.dy * PITCH_PER_PIXEL),
    );
    self.wanted = min(
      self.distance_for(ZOOM_FAR_TILES),
      max(
        MIN_DISTANCE,
        self.wanted * exp(look.wheel * ZOOM_PER_SCROLL),
      ),
    );
    self.current += (self.wanted - self.current) * min(1.0, dt * ZOOM_RATE);

    if self.started {
      let share = min(1.0, dt * FOLLOW_RATE);
      let [fx, fy, fz] = self.focus;

      self.focus = [
        fx + (target[0] - fx) * share,
        fy + (target[1] - fy) * share,
        fz + (target[2] - fz) * share,
      ];
    } else {
      self.focus = target;
      self.started = true;
    }

    if self.first_person {
      return self.through_the_eyes(dt, target);
    }

    let span = self.current;
    let mut clear_pitch = self.pitch;
    let mut reach = span;

    // Counted by whole steps, each pitch worked out from its number, so that the pitch
    // tried does not drift from a multiple of the step above where the drag left it.
    let mut step: u32 = 0;

    while clear_pitch < MAX_PITCH && self.blocked_along(&ground, clear_pitch, span) < span {
      step += 1;
      clear_pitch = self.pitch + f64::from(step) * PITCH_STEP;
    }

    if clear_pitch >= MAX_PITCH {
      reach = max(
        NEAREST_BLOCKED,
        self.blocked_along(&ground, MAX_PITCH, span),
      );
    }

    self.lift += (min(MAX_PITCH, clear_pitch) - self.pitch - self.lift) * min(1.0, dt * LIFT_RATE);

    let used = min(MAX_PITCH, self.pitch + self.lift);
    let dir_x = sin(self.yaw) * cos(used);
    let dir_y = sin(used);
    let dir_z = cos(self.yaw) * cos(used);
    let [fx, fy, fz] = self.focus;
    let (x, z) = (fx + dir_x * reach, fz + dir_z * reach);
    let mut y = max(fy + dir_y * reach, self.clearance_over(ground(x, z)));
    let surface = self.sea_level * self.tile_meters;

    // The camera never sits in the surface of the sea, where the water would be cut away
    // in front of the lens: following a diver, it stays properly under.
    if self.submerged() && (y - surface - SURFACE_BAND_ABOVE).abs() < SURFACE_BAND_HALF {
      y = surface - HELD_UNDER;
    }

    CameraView {
      position: [x, y, z],
      look_at: self.focus,
    }
  }

  /// The first-person view for one frame: at the target, looking along the yaw and
  /// pitch, with a walker's bob.
  fn through_the_eyes(&mut self, dt: f64, target: [f64; 3]) -> CameraView {
    let level = cos(self.pitch);
    let covered = distance(target, self.focus);
    let [x, y, z] = target;

    self.stride += min(1.0, covered * BOB_PER_METER) * dt * BOB_RATE;
    self.focus = target;

    CameraView {
      position: [
        x,
        y + sin(self.stride) * BOB_HEIGHT * min(1.0, covered * BOB_FULL_PER_METER),
        z,
      ],
      look_at: [
        x - sin(self.yaw) * level,
        y - sin(self.pitch),
        z - cos(self.yaw) * level,
      ],
    }
  }
}
