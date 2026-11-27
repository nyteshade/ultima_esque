//! The figures of wet ground, as the shaders of what rain falls on read them.

use rules::wet_ground::{WET_DARKER, WET_SMOOTHER};

use crate::narrow::narrow;
use crate::shader_source::WgslConstant;

/// How soaking darkens a surface and smooths it to light (`rules::wet_ground`), as WGSL
/// `const` lines: `WET_DARKER`, the share of its colour it loses, and `WET_SMOOTHER`, the
/// roughness it takes off. How wet it is travels in the frame's group (`wetness()` of
/// scene/frame.wgsl).
pub(crate) fn wet_constants() -> Vec<WgslConstant> {
  vec![
    WgslConstant::F32("WET_DARKER", narrow(WET_DARKER)),
    WgslConstant::F32("WET_SMOOTHER", narrow(WET_SMOOTHER)),
  ]
}
