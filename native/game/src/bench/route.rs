//! The path a bench flies.

use std::fs;
use std::path::Path;

use render::Camera;
use serde::Deserialize;

use crate::game_error::GameError;

/// The fewest waypoints a route can have: a start and an end.
const FEWEST_WAYPOINTS: usize = 2;

/// A fixed flight over the map, so that two bench runs draw the same frames.
///
/// A route file is JSON with exactly these entries, in camelCase. Waypoints are not wrapped:
/// a route that leaves the map's east edge names tiles beyond the map's width, and the flight
/// carries on over the seam.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Route {
  /// What the route is for, in words.
  pub description: String,
  /// Speed of the flight, in meters per second. Above zero.
  pub speed_meters_per_second: f64,
  /// Height of the flight, in meters above sea level, the same all the way.
  pub height_meters: f64,
  /// Tilt of the view, in degrees: negative looks down. The view faces along each leg.
  pub pitch_degrees: f64,
  /// The points flown through in order, each as tiles east and south of the map's corner. At
  /// least two, and no two in a row the same.
  pub waypoints_tiles: Vec<[f64; 2]>,
}

impl Route {
  /// Reads a route from JSON text.
  ///
  /// # Errors
  ///
  /// A message saying what is wrong: not JSON of the right shape, a number that is not
  /// finite, a speed of zero or less, a pitch beyond the camera's limit, fewer than two
  /// waypoints, or two waypoints in a row at the same place.
  pub fn parse(text: &str) -> Result<Self, String> {
    let route: Self = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let steepest = Camera::STEEPEST_PITCH_DEGREES;
    let speed = route.speed_meters_per_second;

    if !(speed.is_finite() && speed > 0.0) {
      return Err(format!(
        "speedMetersPerSecond is {speed}, expected a speed above zero"
      ));
    }

    if !route.height_meters.is_finite() {
      return Err(format!(
        "heightMeters is {}, expected a finite height",
        route.height_meters
      ));
    }

    if !(-steepest..=steepest).contains(&route.pitch_degrees) {
      return Err(format!(
        "pitchDegrees is {}, expected -{steepest} to {steepest}",
        route.pitch_degrees
      ));
    }

    if route.waypoints_tiles.len() < FEWEST_WAYPOINTS {
      return Err(format!(
        "{} waypoints, expected at least {FEWEST_WAYPOINTS}",
        route.waypoints_tiles.len()
      ));
    }

    if let Some([x, y]) = route
      .waypoints_tiles
      .iter()
      .find(|[x, y]| !(x.is_finite() && y.is_finite()))
    {
      return Err(format!(
        "waypoint {x},{y}, expected finite tile coordinates"
      ));
    }

    if let Some(pair) = route
      .waypoints_tiles
      .windows(2)
      .find(|pair| pair[0] == pair[1])
    {
      return Err(format!(
        "waypoint {},{} twice in a row, expected each leg to go somewhere",
        pair[0][0], pair[0][1]
      ));
    }

    Ok(route)
  }

  /// Reads a route file.
  ///
  /// # Errors
  ///
  /// [`GameError::ReadRoute`] if the file cannot be read, or [`GameError::Route`] with the
  /// message of [`Route::parse`].
  pub fn load(path: &Path) -> Result<Self, GameError> {
    let text = fs::read_to_string(path).map_err(|source| GameError::ReadRoute {
      path: path.to_path_buf(),
      source,
    })?;

    Self::parse(&text).map_err(|message| GameError::Route {
      path: path.to_path_buf(),
      message,
    })
  }

  /// Length of the whole route, in tiles.
  #[must_use]
  pub fn length_tiles(&self) -> f64 {
    self
      .waypoints_tiles
      .windows(2)
      .map(|pair| leg_length(pair[0], pair[1]))
      .sum()
  }
}

/// Distance between two waypoints, in tiles.
pub(super) fn leg_length([ax, ay]: [f64; 2], [bx, by]: [f64; 2]) -> f64 {
  let (dx, dy) = (bx - ax, by - ay);

  (dx * dx + dy * dy).sqrt()
}
