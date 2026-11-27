//! Where a village's windmill stands. Mirrors `renderer/mill-site.js`.

use crate::spot::Spot;
use world::js_number::cos;
use world::{Facing, Landmark, Manifest, WorldSampler};

/// The kind of settlement that has a mill. Same value as the `'village'` in mill-site.js.
const MILL_VILLAGE: &str = "village";

/// The village's own x is turned into an angle by this, in radians per tile, so that
/// each village's mill is off to a different side. Same value as the `7.3` in
/// mill-site.js.
const SIDE_TURN: f64 = 7.3;

/// Farthest the mill is to one side of the village's footprint, in tiles. Same value as
/// `SIDE_REACH` in mill-site.js.
const SIDE_REACH: f64 = 1.5;

/// How far behind the village's footprint the mill is, in tiles: 13.5 m off the back
/// wall, which clears the sails (8 m) with a cart's way between. Same value as `BEHIND`
/// in mill-site.js.
const BEHIND: f64 = 1.35;

/// The mill's ground must be this far above the sea, in tiles. Same value as the `0.04`
/// in mill-site.js.
const DRY: f64 = 0.04;

/// A blocked value of this or more is ground nothing can stand on. Same value as the
/// `0.5` in mill-site.js and in the sampler's own notes.
const BLOCKED_FROM: f64 = 0.5;

/// Works out where a village's windmill stands: a little way behind the village, on the
/// side away from its gate and so from its road, if the ground there is dry and open (a
/// village that covers no ground to speak of and faces south has it a little way north).
/// `None` if the landmark is not a village or has nowhere to put one.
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

  let (half_x, half_y) = landmark.half_extent_on_map();
  let side = cos(landmark.x * SIDE_TURN);
  // Behind is away from the gate: north of a village whose gate looks south.
  let (x, y) = match landmark.facing {
    Facing::East => (
      landmark.x - (BEHIND + half_x),
      landmark.y + side * (SIDE_REACH + half_y),
    ),
    Facing::West => (
      landmark.x + (BEHIND + half_x),
      landmark.y + side * (SIDE_REACH + half_y),
    ),
    Facing::North => (
      landmark.x + side * (SIDE_REACH + half_x),
      landmark.y + (BEHIND + half_y),
    ),
    _ => (
      landmark.x + side * (SIDE_REACH + half_x),
      landmark.y - (BEHIND + half_y),
    ),
  };
  let dry = sampler.height_at(x, y) > manifest.sea_level + DRY;

  (dry && sampler.blocked_at(x, y) < BLOCKED_FROM).then_some(Spot { x, y })
}
