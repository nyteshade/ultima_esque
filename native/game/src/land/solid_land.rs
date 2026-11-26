//! The one land a run draws and walks.

use std::sync::Arc;

use world::World;

use super::land::Land;
use super::land_solids::LandSolids;
use crate::options::LandOptions;

/// The land `options` asks for on `world`, to be handed both to the scene that draws it
/// ([`super::new_scene`]) and to whoever walks it ([`land_solids`]), so that the two read
/// one answer and build each model once. `None` when the options ask for the bare ground
/// or for one model looked at alone.
#[must_use]
pub fn shared_land(world: &Arc<World>, options: &LandOptions) -> Option<Arc<Land>> {
  (!options.bare && options.model.is_none())
    .then(|| Arc::new(Land::new(Arc::clone(world), options.quality)))
}

/// Where `land` is solid to someone walking `world`, with the floors and steps it has
/// built to stand on, or `None` on bare ground, where nothing stands.
#[must_use]
pub fn land_solids(world: &World, land: Option<&Arc<Land>>) -> Option<Arc<LandSolids>> {
  land.map(|land| Arc::new(LandSolids::of_land(world, land)))
}
