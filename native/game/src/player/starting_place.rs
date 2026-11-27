//! Where the avatar is first set down. Mirrors the start of `renderer/main.js`.

use std::sync::Arc;

use world::{World, WorldSampler};

use super::find_open_spot::find_open_spot;
use super::obstacles::Obstacles;
use crate::game_error::GameError;
use crate::land::LandSolids;

/// How far south of the middle of the first landmark's footprint the avatar is set down,
/// in tiles, beyond half the footprint. Same value as the `+ 1` in
/// `home.y + home.footprintTiles / 2 + 1` in main.js.
const BESIDE_HOME: f64 = 1.0;

/// Half of a footprint, and the middle of a map with no landmarks.
const HALVES: f64 = 2.0;

/// Where the browser version sets the avatar down, in tiles: an open spot just south of
/// the world's first landmark, or the middle of a world with no landmarks. Open is clear
/// of the ground's own rules and of `solids`, the outlines of what is drawn there.
///
/// # Errors
///
/// [`GameError::World`] or [`GameError::Rules`] when the world cannot be walked in, or
/// [`GameError::Render`] when what stands there cannot be worked out.
pub fn starting_place(
  world: &World,
  solids: Option<Arc<LandSolids>>,
) -> Result<(f64, f64), GameError> {
  let manifest = &world.manifest;
  let sampler = WorldSampler::new(world)?;
  let obstacles = Obstacles::new(world, &sampler, solids)?;
  let (x, y) = manifest.landmarks.first().map_or(
    (
      f64::from(manifest.width_tiles) / HALVES,
      f64::from(manifest.height_tiles) / HALVES,
    ),
    |home| (home.x, home.y + home.footprint_tiles / HALVES + BESIDE_HOME),
  );

  find_open_spot(&obstacles, &sampler, x, y)
}
