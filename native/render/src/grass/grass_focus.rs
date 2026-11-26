//! Where ground cover grows round in one frame.

/// The place grass, flowers and crops are drawn round: the avatar, or the free camera's
/// own place when there is no avatar. `focus` and `standing` of `update` in
/// `renderer/grass/grass.js`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GrassFocus {
  /// Meters east of the map's west edge. Need not be within the map.
  pub east_meters: f64,
  /// Meters south of the map's north edge. Need not be within the map.
  pub south_meters: f64,
  /// Whether the avatar stands there, treading the grass down: not for the free camera,
  /// nor for an avatar in flight.
  pub trodden: bool,
}
