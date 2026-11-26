//! Where a village's windmill stands. Mirrors `renderer/mill-site.js`.

use crate::spot::Spot;
use world::js_number::cos;
use world::{Landmark, Manifest, WorldSampler};

/// The kind of settlement that has a mill. Same value as the `'village'` in mill-site.js.
const MILL_VILLAGE: &str = "village";

/// The village's own x is turned into an angle by this, in radians per tile, so that
/// each village's mill is off to a different side. Same value as the `7.3` in
/// mill-site.js.
const SIDE_TURN: f64 = 7.3;

/// Farthest the mill is to one side of the village, in tiles. Same value as the `1.5`
/// in mill-site.js.
const SIDE_REACH: f64 = 1.5;

/// How far north of the village the mill is, in tiles. Same value as the `1.35` in
/// mill-site.js.
const NORTH: f64 = 1.35;

/// The mill's ground must be this far above the sea, in tiles. Same value as the `0.04`
/// in mill-site.js.
const DRY: f64 = 0.04;

/// A blocked value of this or more is ground nothing can stand on. Same value as the
/// `0.5` in mill-site.js and in the sampler's own notes.
const BLOCKED_FROM: f64 = 0.5;

/// Works out where a village's windmill stands: a little way north of the village, if
/// the ground there is dry and open. `None` if the landmark is not a village or has
/// nowhere to put one.
///
/// Both the picture of the mill and the collision against it ask here, so they agree.
pub fn mill_site(
  manifest: &Manifest,
  sampler: &WorldSampler<'_>,
  landmark: &Landmark,
) -> Option<Spot> {
  if landmark.kind != MILL_VILLAGE {
    return None;
  }

  let x = landmark.x + cos(landmark.x * SIDE_TURN) * SIDE_REACH;
  let y = landmark.y - NORTH;
  let dry = sampler.height_at(x, y) > manifest.sea_level + DRY;

  (dry && sampler.blocked_at(x, y) < BLOCKED_FROM).then_some(Spot { x, y })
}
