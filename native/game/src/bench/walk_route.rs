//! The path a bench walks.

use render::Camera;
use serde::Deserialize;

/// The fewest waypoints a route can have: a start and an end.
const FEWEST_WAYPOINTS: usize = 2;

/// A fixed walk over the map with the camera behind the avatar, so that two bench runs
/// draw the same frames. The avatar is moved by the same step the player's is, so what
/// blocks the player blocks the walk.
///
/// A route file is JSON with exactly these entries, in camelCase, and `"kind": "walk"`,
/// which is what tells it from a flight. Waypoints are not wrapped: a walk that leaves the
/// map's east edge names tiles beyond the map's width.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WalkRoute {
  /// What the route is for, in words.
  pub description: String,
  /// True to run (Shift held) and false to walk.
  pub running: bool,
  /// How many tiles the view behind the avatar spans. Above zero.
  pub view_width_tiles: f64,
  /// Tilt of the view, in degrees: negative looks down on the avatar.
  pub pitch_degrees: f64,
  /// The longest the walk lasts, in seconds, whether or not the last waypoint is reached:
  /// a walk that is blocked ends then instead of never. Above zero.
  pub most_seconds: f64,
  /// The points walked toward in order, each as tiles east and south of the map's corner.
  /// The avatar is set down on the first. At least two, and no two in a row the same.
  pub waypoints_tiles: Vec<[f64; 2]>,
}

impl WalkRoute {
  /// Checks a route read from JSON.
  ///
  /// # Errors
  ///
  /// A message saying what is wrong: a number that is not finite, a view width or a time
  /// of zero or less, a pitch beyond the camera's limit, fewer than two waypoints, or two
  /// waypoints in a row at the same place.
  pub fn checked(self) -> Result<Self, String> {
    let steepest = Camera::STEEPEST_PITCH_DEGREES;

    if !(self.view_width_tiles.is_finite() && self.view_width_tiles > 0.0) {
      return Err(format!(
        "viewWidthTiles is {}, expected a width above zero",
        self.view_width_tiles
      ));
    }

    if !(self.most_seconds.is_finite() && self.most_seconds > 0.0) {
      return Err(format!(
        "mostSeconds is {}, expected a time above zero",
        self.most_seconds
      ));
    }

    if !(-steepest..=steepest).contains(&self.pitch_degrees) {
      return Err(format!(
        "pitchDegrees is {}, expected -{steepest} to {steepest}",
        self.pitch_degrees
      ));
    }

    if self.waypoints_tiles.len() < FEWEST_WAYPOINTS {
      return Err(format!(
        "{} waypoints, expected at least {FEWEST_WAYPOINTS}",
        self.waypoints_tiles.len()
      ));
    }

    if let Some([x, y]) = self
      .waypoints_tiles
      .iter()
      .find(|[x, y]| !(x.is_finite() && y.is_finite()))
    {
      return Err(format!(
        "waypoint {x},{y}, expected finite tile coordinates"
      ));
    }

    if let Some(pair) = self
      .waypoints_tiles
      .windows(2)
      .find(|pair| pair[0] == pair[1])
    {
      return Err(format!(
        "waypoint {},{} twice in a row, expected each leg to go somewhere",
        pair[0][0], pair[0][1]
      ));
    }

    Ok(self)
  }
}
