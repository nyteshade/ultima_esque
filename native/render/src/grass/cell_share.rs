//! How much of a patch's clumps a frame can show at most.

use rules::grass::GrassCell;
use world::js_number::{hypot, hypot3};

use super::blade_pixels::{blade_pixels, seen_share};
use super::clump_fade::{cover_fade, widening};
use super::grass_tier::PatchKey;

/// What a patch is looked at from in one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellSight {
  /// Where ground cover grows round: meters east and south, on the same copy of the map
  /// as the cells' numbers.
  pub focus: [f64; 2],
  /// Where the eye is: meters east, above sea level, and south, likewise.
  pub eye: [f64; 3],
  /// The picture's height, in pixels.
  pub picture_height_pixels: f64,
  /// The tangent of half the angle the view spans up and down (`Camera::half_extents`).
  pub half_height_tangent: f64,
}

/// How far `at` is outside the stretch from `low` to `high`: 0 within it.
fn outside(at: f64, low: f64, high: f64) -> f64 {
  (low - at).max(at - high).max(0.0)
}

/// The most the cover shows of itself anywhere in the patch `patch` in one frame, 0–1, on
/// a map whose cells are of the size `cell`:
/// its fade (`cover_fade`) at the corner of the patch nearest the focus, or less where
/// even there a blade `widest_meters` wide would be too narrow on screen to show. The
/// patch's roots lie from `low` to `high` meters above sea level.
///
/// The cover shows no more anywhere in the patch, so a patch that answers 0 need not be
/// drawn, and of one that answers less than whole only the clumps `kept_share` keeps
/// need be sent.
#[must_use]
pub fn cell_share(
  (tier, key): PatchKey,
  cell: GrassCell,
  low: f64,
  high: f64,
  widest_meters: f64,
  sight: &CellSight,
) -> f64 {
  let [column, row] = key.map(f64::from);
  let [west, north] = [column * cell.width, row * cell.depth];
  let [wide, deep] = tier.span_meters(cell);
  let [focus_east, focus_south] = sight.focus;
  let [eye_east, eye_height, eye_south] = sight.eye;
  let from_focus = hypot(
    outside(focus_east, west, west + wide),
    outside(focus_south, north, north + deep),
  );
  let from_eye = hypot3(
    outside(eye_east, west, west + wide),
    outside(eye_height, low, high),
    outside(eye_south, north, north + deep),
  );
  let fade = cover_fade(from_focus);

  // An eye inside the patch is no distance from it: its nearest blades are as wide as
  // the screen, and wholly seen.
  if from_eye <= 0.0 {
    return fade;
  }

  // Elsewhere in the patch the cover has thinned further and its clumps are wider: no
  // blade is wider than where it has thinned most.
  fade.min(seen_share(blade_pixels(
    widest_meters * widening(0.0),
    from_eye,
    sight.picture_height_pixels,
    sight.half_height_tangent,
  )))
}
