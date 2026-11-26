//! The ground as rabbits know it: where one can be, and where hares are white.

use world::{Manifest, WorldSampler};

use crate::dry_ground::is_dry_ground;
use crate::terrain_id_at::terrain_id_at;

/// Country where rabbits live. Same values as `RABBIT_HOME` in rabbit-warren.js.
pub const RABBIT_HOME: [&str; 8] = [
  "grass", "scrub", "farmland", "hills", "savanna", "forest", "tundra", "snow",
];

/// Country where the hares are white, to be lost against the snow. Same values as
/// `WHITE_COUNTRY`.
pub const WHITE_COUNTRY: [&str; 2] = ["tundra", "snow"];

/// The ground as rabbits know it: `rabbitLand` in rabbit-warren.js. `blocked` says where
/// nothing can stand, at a point in tiles: water, walls, trees, boulders and hedges.
pub struct RabbitLand<'world, Blocked: Fn(f64, f64) -> bool> {
  /// The world manifest, for its terrains, its sea level and the size of a tile.
  pub manifest: &'world Manifest,
  /// World lookups.
  pub sampler: &'world WorldSampler<'world>,
  /// True where nothing can stand, at a point in tiles.
  pub blocked: Blocked,
}

impl<Blocked: Fn(f64, f64) -> bool> RabbitLand<'_, Blocked> {
  /// Whether the terrain at a point, in meters east and south, is one of `country`.
  /// False where there is no terrain to read.
  fn is_country(&self, x: f64, z: f64, country: &[&str]) -> bool {
    let tile = self.manifest.tile_size_meters;

    terrain_id_at(self.manifest, self.sampler, x / tile, z / tile)
      .is_ok_and(|id| country.contains(&id))
  }

  /// How far the map runs before it wraps, west to east, in meters. Mirrors `width`.
  pub fn width(&self) -> f64 {
    f64::from(self.manifest.width_tiles) * self.manifest.tile_size_meters
  }

  /// How far the map runs before it wraps, north to south, in meters. Mirrors `depth`.
  pub fn depth(&self) -> f64 {
    f64::from(self.manifest.height_tiles) * self.manifest.tile_size_meters
  }

  /// Says whether a rabbit can be at a point, in meters east and south: its own kind of
  /// country, open, and above all the sea is drawn at. Mirrors `homely`.
  pub fn homely(&self, x: f64, z: f64) -> bool {
    let tile = self.manifest.tile_size_meters;

    self.is_country(x, z, &RABBIT_HOME)
      && !(self.blocked)(x / tile, z / tile)
      && is_dry_ground(
        self.sampler.height_at(x / tile, z / tile),
        self.manifest.sea_level,
        tile,
      )
  }

  /// Says whether hares are white at a point, in meters east and south. Mirrors `white`,
  /// which throws where there is no terrain to read; this answers false there. A rabbit
  /// asks only where it has just found ground, which has a terrain.
  pub fn white(&self, x: f64, z: f64) -> bool {
    self.is_country(x, z, &WHITE_COUNTRY)
  }

  /// Ground height at a point, all in meters. Mirrors `height`.
  pub fn height(&self, x: f64, z: f64) -> f64 {
    let tile = self.manifest.tile_size_meters;

    self.sampler.height_at(x / tile, z / tile) * tile
  }
}
