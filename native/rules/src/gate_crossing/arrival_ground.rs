//! Whether the ground at a place can be arrived on. Mirrors `arrivalGround` in
//! `renderer/gate-crossing.js`.

use world::{Manifest, WorldSampler};

/// The ground a traveller is set down on must be this far above the sea, in tiles. Same
/// value as `DRY_ABOVE` in gate-crossing.js.
const DRY_ABOVE: f64 = 0.02;

/// A blocked value of this or more is ground nothing can stand on, as the sampler has it.
/// Same value as `BLOCKED_FROM` in gate-crossing.js.
const BLOCKED_FROM: f64 = 0.5;

/// Says whether the ground at a place, in tiles, can be arrived on: dry land that can be
/// walked. What stands on it, a tree or a wall, is for the caller to ask its collision.
pub fn arrival_ground(manifest: &Manifest, sampler: &WorldSampler<'_>, x: f64, y: f64) -> bool {
  sampler.height_at(x, y) > manifest.sea_level + DRY_ABOVE
    && sampler.blocked_at(x, y) < BLOCKED_FROM
}
