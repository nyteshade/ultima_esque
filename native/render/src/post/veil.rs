//! The dark a crossing between two gates fades the picture through.

use crate::narrow::narrow;
use crate::shader_source::WgslConstant;

/// The colour the picture fades to on the way through a gate, as the sRGB bytes of red,
/// green and blue: a night sky's near-black. Same value as the `background:#05060c` of
/// the veil in `renderer/waystone-travel.js`.
const VEIL_COLOR: [u8; 3] = [0x05, 0x06, 0x0c];

/// The veil's colour as output.wgsl reads it, a WGSL `const` line: sRGB-encoded, each part
/// from 0 to 1, since the browser lays its veil over the page in that encoding.
pub(super) fn veil_constants() -> [WgslConstant; 1] {
  [WgslConstant::Vec3(
    "VEIL_COLOR",
    VEIL_COLOR.map(|part| narrow(f64::from(part) / f64::from(u8::MAX))),
  )]
}
