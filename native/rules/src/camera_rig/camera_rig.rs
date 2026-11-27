//! The rig's state, its zoom and its two views.

use std::f64::consts::PI;

use world::Manifest;
use world::js_number::{max, tan};

/// View width of the near zoom preset, in tiles. Same value as `ZOOM_PRESETS.near` in
/// camera.js.
pub const ZOOM_NEAR_TILES: f64 = 4.0;

/// View width of the middle zoom preset, in tiles. Same value as `ZOOM_PRESETS.middle`.
pub const ZOOM_MIDDLE_TILES: f64 = 11.0;

/// View width of the far zoom preset, in tiles, and the widest the view zooms out to.
/// Same value as `ZOOM_PRESETS.far`.
pub const ZOOM_FAR_TILES: f64 = 64.0;

/// Closest the camera comes to the avatar, in meters. Same value as `MIN_DISTANCE`.
pub(super) const MIN_DISTANCE: f64 = 2.5;

/// The lowest the third-person camera sits, in radians above level. Same value as
/// `MIN_PITCH`.
pub(super) const MIN_PITCH: f64 = 0.12;

/// How far up or down the first-person view can tilt, in radians. Same value as
/// `FIRST_PERSON_PITCH`.
pub(super) const FIRST_PERSON_PITCH: f64 = 1.35;

/// The highest the camera sits, in radians above level: nearly overhead. Same value as
/// `MAX_PITCH`.
pub(super) const MAX_PITCH: f64 = 1.45;

/// The view's vertical field, in degrees. Same value as the `PerspectiveCamera(45, …)`.
const FIELD_OF_VIEW_DEGREES: f64 = 45.0;

/// Half of the field is what its tangent is taken of. Same value as `camera.fov / 2`.
const HALVES: f64 = 2.0;

/// Degrees in half a turn: `THREE.MathUtils.degToRad` multiplies by pi over this.
const DEGREES_PER_PI: f64 = 180.0;

/// The orbit angle the camera starts at, in radians. Same value as `let yaw = 0.6`.
const START_YAW: f64 = 0.6;

/// The height the camera starts at, in radians above level. Same value as
/// `let pitch = 0.55`.
const START_PITCH: f64 = 0.55;

/// How far from the avatar the camera starts, in meters. Same value as `wanted = 30`.
const START_DISTANCE: f64 = 30.0;

/// The camera that follows the avatar, between two frames.
///
/// Angles are the browser version's: `yaw` is where the camera stands round the avatar
/// (0 is due south of it, looking north; it grows as the camera swings round to the
/// east), and `pitch` is how high it stands, in radians above level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraRig {
  /// Side of one tile, in meters.
  pub(super) tile_meters: f64,
  /// Height of the sea, in tiles.
  pub(super) sea_level: f64,
  /// The picture's width over its height.
  pub(super) aspect: f64,
  /// Tangent of half the vertical field of view.
  pub(super) tan_half: f64,
  /// Orbit angle, in radians.
  pub(super) yaw: f64,
  /// Height of the camera, in radians above level; in first person, how far the view
  /// tilts down.
  pub(super) pitch: f64,
  /// The distance from the avatar the camera is zooming to, in meters.
  pub(super) wanted: f64,
  /// The distance it is at, in meters.
  pub(super) current: f64,
  /// False until the first frame, and after a change of view: the camera then jumps to
  /// its subject instead of gliding there.
  pub(super) started: bool,
  /// How far the camera is raised above its pitch to see over the ground, in radians.
  pub(super) lift: f64,
  /// True while looking through the avatar's eyes.
  pub(super) first_person: bool,
  /// How far through a walker's bob the first-person view is, in radians.
  pub(super) stride: f64,
  /// What the camera is looking at: it trails the avatar a little, in meters.
  pub(super) focus: [f64; 3],
}

impl CameraRig {
  /// A rig for a world, behind the avatar at the browser version's starting angle and
  /// distance, for a picture of the given `aspect` (its width over its height).
  ///
  /// The rig is given the picture's shape when it is made, because a zoom is a width in
  /// tiles and the distance that shows that width depends on the shape: a rig that did
  /// not yet know its shape would turn the first [`CameraRig::set_view_width`] into the
  /// wrong distance.
  #[must_use]
  pub fn new(manifest: &Manifest, aspect: f64) -> Self {
    Self {
      tile_meters: manifest.tile_size_meters,
      sea_level: manifest.sea_level,
      aspect,
      tan_half: tan(FIELD_OF_VIEW_DEGREES / HALVES * (PI / DEGREES_PER_PI)),
      yaw: START_YAW,
      pitch: START_PITCH,
      wanted: START_DISTANCE,
      current: START_DISTANCE,
      started: false,
      lift: 0.0,
      first_person: false,
      stride: 0.0,
      focus: [0.0; 3],
    }
  }

  /// The distance, in meters, from which the view spans `width_tiles` at the avatar.
  pub(super) fn distance_for(&self, width_tiles: f64) -> f64 {
    width_tiles * self.tile_meters / (HALVES * self.tan_half * self.aspect)
  }

  /// The farthest the camera ever stands from what it looks at, in meters, in a picture
  /// `aspect` wide over its height: the widest zoom's distance ([`ZOOM_FAR_TILES`]). A
  /// wider picture shows the same width from nearer.
  #[must_use]
  pub fn widest_distance(manifest: &Manifest, aspect: f64) -> f64 {
    Self::new(manifest, aspect).distance_for(ZOOM_FAR_TILES)
  }

  /// Current orbit angle, in radians. Movement is steered by it.
  #[must_use]
  pub fn yaw(&self) -> f64 {
    self.yaw
  }

  /// How high the camera stands, in radians above level; in first person, how far the
  /// view tilts down.
  #[must_use]
  pub fn pitch(&self) -> f64 {
    self.pitch
  }

  /// Current distance from the avatar, in meters.
  #[must_use]
  pub fn distance(&self) -> f64 {
    self.current
  }

  /// How many tiles the view spans at the avatar.
  #[must_use]
  pub fn view_width_tiles(&self) -> f64 {
    self.current * HALVES * self.tan_half * self.aspect / self.tile_meters
  }

  /// Zooms to span this many tiles, no closer than the nearest the camera comes.
  pub fn set_view_width(&mut self, width_tiles: f64) {
    self.wanted = max(MIN_DISTANCE, self.distance_for(width_tiles));
  }

  /// True while looking through the avatar's eyes.
  #[must_use]
  pub fn first_person(&self) -> bool {
    self.first_person
  }

  /// Switches between first and third person. The first-person view starts level; back in
  /// third person the camera is no lower than it may sit.
  pub fn toggle_first_person(&mut self) {
    self.first_person = !self.first_person;
    self.pitch = if self.first_person {
      0.0
    } else {
      max(MIN_PITCH, self.pitch)
    };
    self.started = false;
  }

  /// Call when the picture changes shape: `aspect` is its width over its height.
  pub fn resize(&mut self, aspect: f64) {
    self.aspect = aspect;
  }

  /// Puts the camera at an orbit angle and a height, both in radians, as a drag would
  /// have left it. The browser version has no call for this (it only drags there); the
  /// command line does, to take a picture from a stated side. The next
  /// [`CameraRig::update`] brings the height within the view's limits.
  pub fn turn_to(&mut self, yaw: f64, pitch: f64) {
    self.yaw = yaw;
    self.pitch = pitch;
    self.started = false;
  }
}
