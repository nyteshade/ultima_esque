//! Where a figure stands and how it is posed.

use rules::character::FigurePose;

/// One figure for one frame. Positions are in meters with x east, y up from sea level and z
/// south, as the camera's are; they need not be wrapped onto the map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FigurePlacement {
  /// Meters east of the map's west edge, at the soles.
  pub east_meters: f64,
  /// Height of the soles, in meters above sea level.
  pub height_meters: f64,
  /// Meters south of the map's north edge.
  pub south_meters: f64,
  /// Which way the figure faces, in radians about the vertical: 0 faces south, a quarter
  /// turn faces east. `AvatarState::heading`.
  pub heading: f64,
  /// The angle of every joint.
  pub pose: FigurePose,
}
