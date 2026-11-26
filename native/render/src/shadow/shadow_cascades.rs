//! The four shadow maps of one frame.

use super::ground_span::GroundSpan;
use super::shadow_cascade::ShadowCascade;
use crate::pass_timer::TimedPass;

/// How many shadow maps there are. One map, as the browser version has, must choose between
/// a sharp shadow at the avatar's feet and any shadow at all in the distance; several nested
/// ones give both.
pub const CASCADE_COUNT: usize = TimedPass::SHADOWS;

/// Each map reaches this many times as far as the one before, and its texels are that many
/// times coarser. With four maps the smallest then reaches 1/27 of the whole: at the middle
/// zoom that is 5.7 meters round the avatar at half a centimeter a texel, where the browser
/// version's one map has 7.5 centimeters.
pub const CASCADE_RATIO: f64 = 3.0;

/// The four columns of ground the shadow maps cover this frame, the smallest first: all
/// centred on `focus` (what the camera looks at, relative to the camera's place), the
/// largest reaching `reach_meters` either side of it. The rest is as
/// [`ShadowCascade::fit`].
#[must_use]
pub fn shadow_cascades(
  light_direction: [f64; 3],
  focus: [f64; 3],
  camera_place: (f64, f64),
  reach_meters: f64,
  span: GroundSpan,
  most_meters: f64,
  map_texels: f64,
) -> [ShadowCascade; CASCADE_COUNT] {
  let mut half_meters = reach_meters;
  let mut cascades = [ShadowCascade::fit(
    light_direction,
    focus,
    camera_place,
    half_meters,
    span,
    most_meters,
    map_texels,
  ); CASCADE_COUNT];

  // Filled from the largest down: each is a third of the one after it.
  for cascade in cascades.iter_mut().rev().skip(1) {
    half_meters /= CASCADE_RATIO;
    *cascade = ShadowCascade::fit(
      light_direction,
      focus,
      camera_place,
      half_meters,
      span,
      most_meters,
      map_texels,
    );
  }

  cascades
}
