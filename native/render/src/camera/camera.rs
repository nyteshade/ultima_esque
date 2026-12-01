//! A free camera: where it is and which way it looks.

use glam::camera::rh::proj::directx::perspective_infinite_reverse;
use glam::camera::rh::view::look_to_mat4;
use glam::{Mat4, Vec3};
use rules::{field_of_view_radians, half_height_tangent};
use world::wrap::wrap_coord;

use crate::narrow::narrow;

/// Nearest distance that is drawn, in meters: a hand's breadth. The browser version's 0.5
/// (camera.js) suited a camera that never came indoors; inside a room the camera stands
/// within half a meter of a wall or a door frame, and anything nearer than this distance is
/// cut open. There is no far limit: depth runs from 1 here to 0 at infinity (reversed) in a
/// 32-bit float, whose steps shrink with the depth itself, so a nearer start costs the far
/// ground no precision.
pub(crate) const NEAR_METERS: f64 = 0.1;

/// A camera that flies freely over the map.
///
/// Positions are in meters with x east, y up from sea level and z south, as in the browser
/// version; a tile coordinate times the tile size is a position.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
  /// Meters east of the map's west edge.
  pub east_meters: f64,
  /// Meters above sea level.
  pub height_meters: f64,
  /// Meters south of the map's north edge.
  pub south_meters: f64,
  /// Compass bearing of the view, in radians: 0 north, a quarter turn east.
  yaw: f64,
  /// Angle of the view above level, in radians: negative looks down. Kept within
  /// [`Camera::STEEPEST_PITCH_DEGREES`] of level.
  pitch: f64,
}

impl Camera {
  /// The steepest the view tilts up or down, in degrees: one degree short of vertical, where
  /// "sideways" stops having a meaning and the view could flip.
  pub const STEEPEST_PITCH_DEGREES: f64 = 89.0;

  /// A camera at a position, looking along a compass bearing (`yaw_radians`, 0 north, a
  /// quarter turn east) tilted `pitch_radians` above level. A pitch steeper than
  /// [`Camera::STEEPEST_PITCH_DEGREES`] is brought back to it.
  #[must_use]
  pub fn new(
    east_meters: f64,
    height_meters: f64,
    south_meters: f64,
    yaw_radians: f64,
    pitch_radians: f64,
  ) -> Self {
    let mut camera = Self {
      east_meters,
      height_meters,
      south_meters,
      yaw: yaw_radians,
      pitch: 0.0,
    };
    camera.turn(0.0, pitch_radians);

    camera
  }

  /// A camera at `position` aimed at `target`, both as meters east, up and south. Aimed
  /// more steeply than [`Camera::STEEPEST_PITCH_DEGREES`] it is brought back to that; with
  /// the two at the same place it looks level and north.
  #[must_use]
  pub fn looking_at(position: [f64; 3], target: [f64; 3]) -> Self {
    let [east, up, south] = [0, 1, 2].map(|axis| target[axis] - position[axis]);
    let level = east.hypot(south);
    // A bearing of 0 is north, which is toward smaller z.
    let yaw = if level > 0.0 { east.atan2(-south) } else { 0.0 };

    Self::new(position[0], position[1], position[2], yaw, up.atan2(level))
  }

  /// Compass bearing of the view, in radians: 0 north, a quarter turn east.
  #[must_use]
  pub fn yaw(&self) -> f64 {
    self.yaw
  }

  /// Angle of the view above level, in radians: negative looks down.
  #[must_use]
  pub fn pitch(&self) -> f64 {
    self.pitch
  }

  /// Unit vector along the view: x east, y up, z south.
  #[must_use]
  pub fn forward(&self) -> [f64; 3] {
    let level = self.pitch.cos();

    [
      self.yaw.sin() * level,
      self.pitch.sin(),
      -self.yaw.cos() * level,
    ]
  }

  /// Level unit vector to the right of the view: x east, y up (always 0), z south.
  #[must_use]
  pub fn right(&self) -> [f64; 3] {
    [self.yaw.cos(), 0.0, self.yaw.sin()]
  }

  /// Unit vector toward the top of the picture: square to the view and to
  /// [`Camera::right`]. x east, y up, z south.
  #[must_use]
  pub fn up(&self) -> [f64; 3] {
    let [rx, _, rz] = self.right();
    let [fx, fy, fz] = self.forward();

    // right x forward, with right level (its y is 0).
    [-rz * fy, rz * fx - rx * fz, rx * fy]
  }

  /// Where the camera is, as metres east, up and south.
  #[must_use]
  pub fn place(&self) -> [f64; 3] {
    [self.east_meters, self.height_meters, self.south_meters]
  }

  /// The view's field from top to bottom, in radians, for a picture whose width over
  /// height is `aspect`: 45 degrees, or taller on a picture narrower than 3:2
  /// (`rules::camera_rig::field_of_view_radians`).
  #[must_use]
  pub fn field_of_view_radians(aspect: f64) -> f64 {
    field_of_view_radians(aspect)
  }

  /// The tangents of half the angles the view spans across and up and down, in that order,
  /// for a picture whose width over height is `aspect`: how far off the view's middle a
  /// point one meter ahead can be and still be seen.
  #[must_use]
  pub fn half_extents(aspect: f64) -> (f64, f64) {
    let up_and_down = half_height_tangent(aspect);

    (up_and_down * aspect, up_and_down)
  }

  /// Turns the view: `yaw_radians` clockwise seen from above, `pitch_radians` upward. The
  /// pitch stops at [`Camera::STEEPEST_PITCH_DEGREES`] either way.
  pub fn turn(&mut self, yaw_radians: f64, pitch_radians: f64) {
    let steepest = Self::STEEPEST_PITCH_DEGREES.to_radians();

    self.yaw += yaw_radians;
    self.pitch = (self.pitch + pitch_radians).clamp(-steepest, steepest);
  }

  /// Moves the camera, in meters: `forward` along the view (so it climbs when looking up),
  /// `right` level and sideways, `up` straight up.
  pub fn fly(&mut self, forward: f64, right: f64, up: f64) {
    let [fx, fy, fz] = self.forward();
    let [rx, _, rz] = self.right();

    self.east_meters += fx * forward + rx * right;
    self.height_meters += fy * forward + up;
    self.south_meters += fz * forward + rz * right;
  }

  /// Brings the position back onto the map after flying off an edge of a map that repeats.
  /// `width_meters` and `depth_meters` are the map's size west to east and north to south.
  pub fn wrap_into(&mut self, width_meters: f64, depth_meters: f64) {
    self.east_meters = wrap_coord(self.east_meters, width_meters);
    self.south_meters = wrap_coord(self.south_meters, depth_meters);
  }

  /// The matrix that takes a point to the screen. The point is given relative to the camera's
  /// place on the map: x meters east of it, y meters above sea level, z meters south of it.
  /// Working from the camera's own place keeps single precision exact wherever on the map,
  /// or however many laps round it, the camera is. `aspect` is the picture's width over its
  /// height.
  pub(crate) fn view_projection(&self, aspect: f64) -> Mat4 {
    let [fx, fy, fz] = self.forward();
    let eye = Vec3::new(0.0, narrow(self.height_meters), 0.0);
    let forward = Vec3::new(narrow(fx), narrow(fy), narrow(fz)).normalize();
    // The pitch limit keeps `forward` off vertical, which `look_to_mat4` requires.
    let view = look_to_mat4(eye, forward, Vec3::Y);
    let projection = perspective_infinite_reverse(
      narrow(field_of_view_radians(aspect)),
      narrow(aspect),
      narrow(NEAR_METERS),
    );

    projection * view
  }
}
