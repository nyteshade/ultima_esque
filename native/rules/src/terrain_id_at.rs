//! The ID of the terrain at a point. Mirrors `terrainIdAt` in
//! `renderer/terrain-id-at.js`, which whereabouts.js and climate.js ask.

use crate::rules_error::RulesError;
use world::{Manifest, WorldSampler};

/// The catalog ID of the strongest terrain at a point, such as `grass`. The point is in
/// tiles and wraps at the map's edges.
///
/// # Errors
///
/// [`RulesError::NoTerrainThere`] when a coordinate is not finite, and
/// [`RulesError::TerrainNotListed`] when the grid names a terrain the manifest lacks.
/// The JavaScript throws a `RangeError` with the same words in both cases.
pub(crate) fn terrain_id_at<'manifest>(
  manifest: &'manifest Manifest,
  sampler: &WorldSampler<'_>,
  x: f64,
  y: f64,
) -> Result<&'manifest str, RulesError> {
  let index = sampler
    .terrain_at(x, y)
    .ok_or(RulesError::NoTerrainThere { x, y })?;

  manifest
    .terrains
    .get(usize::from(index))
    .map(|terrain| terrain.id.as_str())
    .ok_or(RulesError::TerrainNotListed {
      index,
      listed: manifest.terrains.len(),
    })
}
