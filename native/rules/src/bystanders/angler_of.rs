//! Where the angler on a settlement's pier stands. Mirrors `anglerOf` in bystanders.js.

use super::bystander::Bystander;
use super::pier_frame::from_pier;
use super::trade::Trade;
use crate::harbour_site::{PIER_LENGTH, harbour_shore};
use world::js_number::round;
use world::{Landmark, Manifest, WorldSampler};

/// The angler stands this far to one side of the pier's middle line, in meters. Same
/// value as the `-0.55` in `anglerOf`.
const ACROSS_METERS: f64 = -0.55;

/// The angler stands this far short of the pier's far end, in meters. Same value as the
/// `0.9` in `anglerOf`.
const SHORT_OF_END_METERS: f64 = 0.9;

/// What the shore point's x and y are multiplied by to make the angler's own number.
/// Same values as the `31` and `17` in `anglerOf`.
const KEY_FROM_X: f64 = 31.0;
/// See [`KEY_FROM_X`].
const KEY_FROM_Y: f64 = 17.0;

/// Finds where the angler on a settlement's pier stands: near its far end, to one side.
/// `None` if the settlement has no pier.
pub fn angler_of(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  landmark: &Landmark,
) -> Option<Bystander> {
  let shore = harbour_shore(manifest, sampler, landmark)?;
  let across = ACROSS_METERS / manifest.tile_size_meters;
  let along = (PIER_LENGTH - SHORT_OF_END_METERS) / manifest.tile_size_meters;
  let spot = from_pier(&shore, across, along);

  Some(Bystander {
    x: spot.x,
    y: spot.y,
    key: round(shore.x * KEY_FROM_X + shore.y * KEY_FROM_Y),
    trade: Trade::Angler,
  })
}
