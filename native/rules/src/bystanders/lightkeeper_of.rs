//! Where a harbour town's lighthouse keeper stands by day. Mirrors `lightkeeperOf` in
//! bystanders.js.

use super::bystander::Bystander;
use super::pier_frame::from_pier;
use super::trade::Trade;
use crate::dry_ground::is_dry_ground;
use crate::harbour_site::{LIGHTHOUSE_ALONG, LIGHTHOUSE_BACK, harbour_shore, lighthouse_site};
use world::js_number::round;
use world::{Landmark, Manifest, WorldSampler};

/// The keeper stands this much farther along the shore than the middle of the tower, in
/// meters, clear of its wall. Same value as `KEEPER_PAST_TOWER` in bystanders.js.
const KEEPER_PAST_TOWER: f64 = 1.2;

/// The keeper stands this much nearer the water than the middle of the tower, in meters,
/// by its door. Same value as `KEEPER_BEFORE_TOWER` in bystanders.js.
const KEEPER_BEFORE_TOWER: f64 = 2.8;

/// What the shore point's x and y are multiplied by to make the keeper's own number.
/// Same values as the `13` and `29` in `lightkeeperOf`.
const KEY_FROM_X: f64 = 13.0;
/// See [`KEY_FROM_X`].
const KEY_FROM_Y: f64 = 29.0;

/// Finds where a harbour town's lighthouse keeper stands by day: outside the tower's
/// door, if the ground there is dry. `None` if the town has no lighthouse or no dry
/// ground at its door.
pub fn lightkeeper_of(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  landmark: &Landmark,
) -> Option<Bystander> {
  let shore = harbour_shore(manifest, sampler, landmark)?;

  lighthouse_site(manifest, sampler, landmark)?;

  let across = (LIGHTHOUSE_ALONG + KEEPER_PAST_TOWER) / manifest.tile_size_meters;
  let along = (KEEPER_BEFORE_TOWER - LIGHTHOUSE_BACK) / manifest.tile_size_meters;
  let spot = from_pier(&shore, across, along);

  let height = sampler.height_at(spot.x, spot.y);

  is_dry_ground(height, manifest.sea_level, manifest.tile_size_meters).then(|| Bystander {
    x: spot.x,
    y: spot.y,
    key: round(shore.x * KEY_FROM_X + shore.y * KEY_FROM_Y),
    trade: Trade::Lightkeeper,
  })
}
