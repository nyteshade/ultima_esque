//! Where a frame's grass, flowers and crops grow round.

use render::GrassFocus;
use rules::grass::BLADE_HEIGHT;
use world::{World, WorldSampler};

use crate::bench::BenchFrame;
use crate::game_error::GameError;
use crate::options::LandOptions;

/// Where ground cover grows round in the frame `view` of `world`: the avatar the camera
/// follows, as `grass.update` is given the camera's target in `renderer/main.js`, or the
/// free camera's own place. `None` when `land` asks for bare ground, for no grass, or for
/// one model looked at alone.
///
/// The avatar treads the grass down while its feet are among the blades: lower above the
/// ground than the tallest blade of a clump stands (`rules::grass::BLADE_HEIGHT`). In
/// flight above that it treads nothing, as the browser version's flying avatar does not.
///
/// # Errors
///
/// [`GameError::World`] when the world's grids are not the shape its manifest says.
pub fn grass_focus(
  world: &World,
  land: &LandOptions,
  view: &BenchFrame,
) -> Result<Option<GrassFocus>, GameError> {
  if land.bare || land.no_grass || land.model.is_some() {
    return Ok(None);
  }

  let Some(avatar) = view.follows else {
    return Ok(Some(GrassFocus {
      east_meters: view.camera.east_meters,
      south_meters: view.camera.south_meters,
      trodden: false,
    }));
  };
  let tile = world.manifest.tile_size_meters;
  let ground = WorldSampler::new(world)?.height_at(avatar.x_tiles, avatar.y_tiles) * tile;

  Ok(Some(GrassFocus {
    east_meters: avatar.x_tiles * tile,
    south_meters: avatar.y_tiles * tile,
    trodden: avatar.altitude_meters < ground + BLADE_HEIGHT,
  }))
}
