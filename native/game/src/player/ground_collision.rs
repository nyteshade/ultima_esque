//! The ground's own part of `rules::Collision`: what can be stood on and how high it is.

use rules::{Collision, RulesError};
use world::{World, WorldSampler};

/// `rules::Collision` for `world` with nothing standing on the ground: the walk grid, the
/// heights, the ice and the bridges' decks, and none of its stand-ins for things (the
/// trunk girths by model name, the circles round landmarks, mills and lighthouses, the
/// hedges between fields). What stands on the land stops a walker by the outlines of the
/// models it is drawn from (`LandSolids`), so that nothing unseen stops it and nothing
/// seen lets it through.
///
/// `rules::Collision` cannot be asked for that part alone, so it is made here from the
/// world's manifest with the landmarks, the prop records and the terrains' names left
/// out, which are the three things its stand-ins are made from. It reads the ground
/// itself through the `sampler` every question hands it, which is the real world's.
/// What `rules` would need for this to be said outright: a `Collision::of_ground(world,
/// sampler)` that makes no stand-ins.
///
/// # Errors
///
/// [`RulesError::World`] when the map is not a whole number of chunks.
pub(super) fn ground_collision(
  world: &World,
  sampler: &WorldSampler<'_>,
) -> Result<Collision, RulesError> {
  let mut manifest = world.manifest.clone();

  // No landmark: no circle round one, and no mill or lighthouse beside one.
  manifest.landmarks.clear();
  // No terrain is the ploughed one: no hedges.
  manifest.terrains.clear();

  // No records: no trunk or boulder by its model's name.
  for chunk in &mut manifest.prop_chunks {
    chunk.count = 0;
  }

  Collision::new(
    &World {
      manifest,
      heights: Vec::new(),
      material_ids: Vec::new(),
      material_weights: Vec::new(),
      blocked: Vec::new(),
      speed: Vec::new(),
      props: Vec::new(),
    },
    sampler,
  )
}
