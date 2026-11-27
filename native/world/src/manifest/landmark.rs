//! One entry of the manifest's `landmarks` list.

use serde::{Deserialize, Serialize};

use super::facing::Facing;
use super::gate::Gate;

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
  /// Rotation about the vertical axis, in radians: how far its front, which looks south
  /// unturned, is turned toward the east. Always [`Facing::turn`] of its facing.
  pub rotation: f64,
  /// Which way its front looks. A settlement's gate is in its front.
  pub facing: Facing,
  /// Height of its ground at its middle, in tiles above sea level. A settlement's ground
  /// is one plane under its whole footprint.
  pub height: f64,
  /// The ground it covers across its front, in tiles, at true scale: a town's is twelve
  /// tiles and more. From `metadata/site-footprints.json`.
  pub width_tiles: f64,
  /// The ground it covers from front to back, in tiles.
  pub depth_tiles: f64,
  /// The greater of the two: the side of the square of ground that holds it.
  pub footprint_tiles: f64,
  /// How high its tallest part stands above its ground, in tiles: a town's tallest roof
  /// is 17 m up.
  pub rise_tiles: f64,
  /// For a walled settlement: where its gateway is. `None` for a place with no wall.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub gate: Option<Gate>,
  /// Radius the avatar cannot walk into, in tiles. 0 for a walled settlement, which is
  /// closed by its wall in the walk grid.
  pub collision_radius_tiles: f64,
  /// How far away it is still drawn, in tiles.
  pub visible_from_tiles: f64,
  /// How many map tiles were merged into this one place.
  pub tiles: u32,
}

/// A size is halved to reach from a footprint's middle to its edge.
const HALVES: f64 = 2.0;

impl Landmark {
  /// How far its ground reaches from its middle along the map's x and along its y, in
  /// tiles. Its width runs across its front and its depth from front to back, so a
  /// place whose front looks east or west lies with its depth along x. A place turned
  /// an eighth of a turn is taken as it lies unturned. Same rule as `groundHalves` in
  /// `shared/landmark-ground.mjs`.
  #[must_use]
  pub fn half_extent_on_map(&self) -> (f64, f64) {
    match self.facing {
      Facing::East | Facing::West => (self.depth_tiles / HALVES, self.width_tiles / HALVES),
      _ => (self.width_tiles / HALVES, self.depth_tiles / HALVES),
    }
  }
}
