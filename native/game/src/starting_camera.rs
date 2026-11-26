//! Where the free camera starts.

use render::Camera;
use world::js_number::max;
use world::{World, WorldSampler};

use crate::game_error::GameError;
use crate::options::{DEFAULT_FLY_PITCH_DEGREES, Options};

/// The middle of the map is this fraction of its width from the corner.
const HALVES: f64 = 2.0;

/// The free camera the command line asked for: at `--at` (or the world's first landmark,
/// or the middle of a world with no landmarks), `--height` meters above the ground or the
/// sea there, looking along `--yaw` (north if not given) and `--pitch` (a little below
/// level if not given).
///
/// # Errors
///
/// [`GameError::World`] when the world's grids are not square.
pub fn starting_camera(options: &Options, world: &World) -> Result<Camera, GameError> {
  let manifest = &world.manifest;
  let sampler = WorldSampler::new(world)?;
  let (x, y) = options
    .at
    .or_else(|| {
      manifest
        .landmarks
        .first()
        .map(|landmark| (landmark.x, landmark.y))
    })
    .unwrap_or((
      f64::from(manifest.width_tiles) / HALVES,
      f64::from(manifest.height_tiles) / HALVES,
    ));
  let tile = manifest.tile_size_meters;
  // The surface under the camera: the ground, or the sea where the ground is below it.
  let surface = max(manifest.sea_level, sampler.height_at(x, y)) * tile;

  Ok(Camera::new(
    x * tile,
    surface + options.height_meters,
    y * tile,
    options.yaw_degrees.unwrap_or(0.0).to_radians(),
    options
      .pitch_degrees
      .unwrap_or(DEFAULT_FLY_PITCH_DEGREES)
      .to_radians(),
  ))
}
