//! One entry of the manifest's `landmarks` list.

use serde::{Deserialize, Serialize};

/// A place that stands on the map: a town, a keep, a cave, a waystone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Landmark {
  /// What sort of place it is, such as `castle` or `village`.
  pub kind: String,
  /// The model that draws it, such as `keep`.
  pub model: String,
  /// Its name, such as `Jorcote Keep`.
  pub name: String,
  /// Centre across the map, in tiles.
  pub x: f64,
  /// Centre down the map, in tiles.
  pub y: f64,
  /// Rotation about the vertical axis, in radians.
  pub rotation: f64,
  /// Height of the ground it stands on, in tiles above sea level.
  pub height: f64,
  /// Side of the square of ground it covers, in tiles.
  pub footprint_tiles: f64,
  /// Radius the avatar cannot walk into, in tiles.
  pub collision_radius_tiles: f64,
  /// How far away it is still drawn, in tiles.
  pub visible_from_tiles: f64,
  /// How many map tiles were merged into this one place.
  pub tiles: u32,
}
