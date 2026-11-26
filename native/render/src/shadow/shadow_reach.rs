//! How far round what the camera looks at shadows are drawn.

use rules::lighting::ShadowCover;

/// The reach is rounded up to a whole one of this many steps per doubling. The camera eases
/// in and out continuously; without steps every frame of a zoom would resize every shadow
/// map, and every shadow's edge would crawl. With two steps per doubling the maps keep one
/// size over a 1.41-fold change of zoom and are at most 1.41 times coarser than the zoom
/// asks for; finer steps would bring the crawling back, coarser ones waste more texels.
const STEPS_PER_DOUBLING: f64 = 2.0;

/// How far shadows reach either side of what the camera looks at, in meters, for a camera
/// `camera_distance` meters from it: the browser version's own square
/// (`rules::lighting::ShadowCover`, 50 to 560 meters growing with the zoom), rounded up to
/// a step so that it holds still while the camera eases.
#[must_use]
pub fn shadow_reach(camera_distance: f64) -> f64 {
  let asked = ShadowCover::around(camera_distance).half_meters;
  let step = (asked.log2() * STEPS_PER_DOUBLING).ceil();

  // A rounding error in the logarithm can land the step just short: never reach less than
  // was asked.
  (step / STEPS_PER_DOUBLING).exp2().max(asked)
}
