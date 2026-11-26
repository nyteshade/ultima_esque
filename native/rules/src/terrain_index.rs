//! Which number the world's grids give a terrain.

use world::{Manifest, WorldSampler};

/// The place of a terrain in the manifest's list, which is the number the grids hold for
/// it: `manifest.terrains.findIndex(...)` in the JavaScript. `None` for a world whose
/// catalog has no such terrain, where JavaScript holds -1, a number no grid holds.
pub(crate) fn terrain_index(manifest: &Manifest, id: &str) -> Option<usize> {
  manifest
    .terrains
    .iter()
    .position(|terrain| terrain.id == id)
}

/// Says whether the strongest terrain at a place, in tiles, is the one `terrain_index`
/// found. Never true for a terrain the catalog lacks, or where there is no terrain to
/// read.
pub(crate) fn is_terrain(
  sampler: &WorldSampler<'_>,
  tx: f64,
  ty: f64,
  index: Option<usize>,
) -> bool {
  index.is_some() && sampler.terrain_at(tx, ty).map(usize::from) == index
}
