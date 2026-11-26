//! Where a village's people work its fields. Mirrors `farmhandsOf` in bystanders.js.

use super::bystander::Bystander;
use super::fields::{HANDS, fields_of, ranked};
use super::trade::Trade;
use world::{Landmark, Manifest, WorldSampler};

/// A farmhand stands at least this far into the field tile on each axis, in tiles. Same
/// value as the `0.3`s in `farmhandsOf`.
const INTO_TILE: f64 = 0.3;

/// The tile's number picks one of this many places across the tile. Same value as the
/// `% 7` in `farmhandsOf`.
const PLACES_ACROSS: u32 = 7;

/// Distance between those places across the tile, in tiles. Same value as the `0.06` in
/// `farmhandsOf`.
const STEP_ACROSS: f64 = 0.06;

/// The tile's number picks one of this many places down the tile. Same value as the
/// `% 11` in `farmhandsOf`.
const PLACES_DOWN: u32 = 11;

/// Distance between those places down the tile, in tiles. Same value as the `0.04` in
/// `farmhandsOf`.
const STEP_DOWN: f64 = 0.04;

/// Finds where a village's people work its fields: a few of the field tiles round it,
/// always the same ones, never right against the houses. A landmark that is no village,
/// or has no fields, has none.
///
/// Both the picture of the workers and whether one is near enough to speak to ask here.
pub fn farmhands_of(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  landmark: &Landmark,
) -> Vec<Bystander> {
  ranked(fields_of(manifest, sampler, landmark))
    .into_iter()
    .take(HANDS)
    .map(|plot| Bystander {
      x: plot.tx + INTO_TILE + f64::from(plot.key % PLACES_ACROSS) * STEP_ACROSS,
      y: plot.ty + INTO_TILE + f64::from(plot.key % PLACES_DOWN) * STEP_DOWN,
      key: f64::from(plot.key),
      trade: Trade::Farmhand,
    })
    .collect()
}
