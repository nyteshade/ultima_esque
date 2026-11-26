//! What the player is holding for one frame of movement.

/// The arguments of `update` in avatar.js, but for the frame's length.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AvatarInput {
  /// Movement intent to the right, -1 to 1.
  pub intent_x: f64,
  /// Movement intent forward, -1 to 1.
  pub intent_y: f64,
  /// True while a Shift key is held: run on foot, boost in flight.
  pub running: bool,
  /// The camera's orbit angle, in radians, which "forward" is measured from. At 0
  /// forward is north; the angle grows as the camera swings round to the east of the
  /// avatar, turning "forward" toward the west. `rig.yaw()` in the browser version.
  pub camera_yaw: f64,
  /// Which way a swimmer wants to go: 1 to dive, -1 to rise, otherwise 0.
  pub depth: f64,
}
