//! How far a clump can reach sideways from its root.

use rules::grass::{
  BLADE_HEIGHT, COVER_KINDS, GUST_IN_STILL_AIR, GUST_PER_WIND, GUST_REACH, SLOW_GUST_SHARE,
  TREAD_PUSH, WIND_LEAN,
};
use world::js_number::hypot;

use super::clump_vertex::ClumpVertex;

/// The most the quicker of the wind's two waves comes to: a sine's crest. The slower adds
/// `rules::grass::SLOW_GUST_SHARE` of the same.
const CREST: f64 = 1.0;

/// The hardest the wind blows, on the scale `SceneAir::wind` is given in.
const HARDEST_WIND: f64 = 1.0;

/// The furthest any corner of a clump can be from the clump's root, level with the
/// ground, in meters, for clumps that are copies of `shapes` at the largest scale any of
/// `rules::grass::COVER_KINDS` is drawn at: the shape's own spread, and as far again as
/// the hardest wind's lean and gust and the avatar's tread together push its tallest
/// corner (`grass_sway` and `grass_push`).
///
/// A cell's clumps root inside the cell; what is seen of them reaches this far outside it,
/// which whoever leaves cells out of a view must allow for.
#[must_use]
pub fn clump_overhang(shapes: &[&[ClumpVertex]]) -> f64 {
  let corners = || shapes.iter().flat_map(|shape| shape.iter());
  let spread = corners()
    .map(|corner| hypot(f64::from(corner.position[0]), f64::from(corner.position[2])))
    .fold(0.0, f64::max);
  let tallest = corners()
    .map(|corner| f64::from(corner.position[1]) / BLADE_HEIGHT)
    .fold(0.0, f64::max);
  let largest = COVER_KINDS
    .iter()
    .map(|kind| kind.scale[0] + kind.scale[1])
    .fold(0.0, f64::max);
  let [gust_east, gust_south] = GUST_REACH;
  let [lean_east, lean_south] = WIND_LEAN;
  let gust = (CREST + SLOW_GUST_SHARE)
    * hypot(gust_east, gust_south)
    * (HARDEST_WIND * GUST_PER_WIND + GUST_IN_STILL_AIR);
  let pushed = gust + HARDEST_WIND * hypot(lean_east, lean_south) + TREAD_PUSH;

  // `blade_bend`: a corner moves by the square of its height, times the clump's scale.
  largest * (spread + tallest * tallest * pushed)
}
