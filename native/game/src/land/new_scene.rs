//! The scene of a world with its land on it.

use std::sync::Arc;

use render::{Gpu, Scene, TargetShape, ThingSource};
use world::World;

use super::land::Land;
use crate::game_error::GameError;
use crate::options::LandOptions;

/// The scene the window, a screenshot and a bench all draw: `world` with `land` standing
/// on it (from [`super::shared_land`]), kept as finely as `options` asks, or the bare
/// ground with no land.
///
/// # Errors
///
/// [`GameError::Render`] as `Scene::new`.
pub fn new_scene(
  gpu: &Gpu,
  world: &Arc<World>,
  shape: TargetShape,
  options: &LandOptions,
  land: Option<Arc<Land>>,
) -> Result<Scene, GameError> {
  let source = land.map(|land| land as Arc<dyn ThingSource>);
  let mut scene = Scene::new(gpu, Arc::clone(world), shape, source)?;

  scene.set_detail(options.detail.starting());
  scene.set_render_scale(gpu, options.render_scale.unwrap_or(1.0))?;

  Ok(scene)
}
