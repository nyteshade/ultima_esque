//! Where a village's miller stands by day. Mirrors `millerOf` in bystanders.js.

use super::bystander::Bystander;
use super::trade::Trade;
use crate::dry_ground::is_dry_ground;
use crate::mill_site::mill_site;
use world::js_number::round;
use world::{Landmark, Manifest, WorldSampler};

/// The miller stands this far east of the middle of the mill, in meters: beside it on
/// the side away from the village, clear of the village's own entrance, so that speaking
/// to him is not taken for going in. Same value as `MILLER_EAST` in bystanders.js.
const MILLER_EAST: f64 = 4.2;

/// The miller stands this far north of the middle of the mill, in meters. Same value as
/// `MILLER_NORTH` in bystanders.js.
const MILLER_NORTH: f64 = 2.5;

/// What the mill's x and y are multiplied by to make the miller's own number. Same
/// values as the `19` and `23` in `millerOf`.
const KEY_FROM_X: f64 = 19.0;
/// See [`KEY_FROM_X`].
const KEY_FROM_Y: f64 = 23.0;

/// Finds where a village's miller stands by day: a few paces from the mill, if the
/// ground there is dry. `None` if the village has no mill or no dry ground before it.
pub fn miller_of(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  landmark: &Landmark,
) -> Option<Bystander> {
  let mill = mill_site(manifest, sampler, landmark)?;
  let x = mill.x + MILLER_EAST / manifest.tile_size_meters;
  let y = mill.y - MILLER_NORTH / manifest.tile_size_meters;

  let height = sampler.height_at(x, y);

  is_dry_ground(height, manifest.sea_level, manifest.tile_size_meters).then(|| Bystander {
    x,
    y,
    key: round(mill.x * KEY_FROM_X + mill.y * KEY_FROM_Y),
    trade: Trade::Miller,
  })
}
