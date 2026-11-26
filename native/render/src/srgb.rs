//! The sRGB curve as shaders read it.

use rules::color::SRGB_CURVE;

use crate::narrow::narrow;
use crate::shader_source::WgslConstant;

/// The WGSL of the two ways through the sRGB curve, `decoded` and `encoded`, for
/// [`crate::shader_source::shader_module`] to put ahead of a shader that needs one. It
/// needs [`srgb_constants`] written ahead of it.
pub(crate) const SRGB_WGSL: &str = include_str!("srgb.wgsl");

/// The five figures of the sRGB curve, as WGSL `const` lines: the same constants
/// `rules::color` decodes a colour with.
pub(crate) fn srgb_constants() -> Vec<WgslConstant> {
  let [
    curve_end,
    curve_slope,
    curve_scale,
    curve_offset,
    curve_exponent,
  ] = SRGB_CURVE;

  vec![
    WgslConstant::F32("SRGB_LINEAR_END", narrow(curve_end)),
    WgslConstant::F32("SRGB_LINEAR_SLOPE", narrow(curve_slope)),
    WgslConstant::F32("SRGB_CURVE_SCALE", narrow(curve_scale)),
    WgslConstant::F32("SRGB_CURVE_OFFSET", narrow(curve_offset)),
    WgslConstant::F32("SRGB_CURVE_EXPONENT", narrow(curve_exponent)),
  ]
}
