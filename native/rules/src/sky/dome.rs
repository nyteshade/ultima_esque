//! The colour of the day sky from the horizon up.

use world::js_number::pow;
use world::noise::smoothstep;

use crate::color::{Rgb, lerp, srgb_to_linear};

/// Colour of the sky by day at the horizon. Same value as `HORIZON_COLOR` in sky.js.
pub const HORIZON: [u8; 3] = [0xc4, 0xd8, 0xec];

/// Colour of the sky by day at the zenith. Same value as `ZENITH_COLOR` in sky.js.
pub const ZENITH: [u8; 3] = [0x3d, 0x78, 0xc8];

/// The blue deepens fastest just above the horizon: the eased height is raised to this.
/// Same value as the `0.6` in `Math.pow(smoothstep(0, 1, up), 0.6)`.
pub const DOME_DEEPENING: f64 = 0.6;

/// Linear colour of the day sky at `up`: 0 at the horizon (and below it), 1 at the zenith.
/// Mirrors the loop over the dome's vertices in `createSky`, which works out `up` as a
/// vertex's height over the dome's radius.
///
/// Goes through `Math.pow`, so an answer can differ from JavaScript's in the last place.
#[must_use]
pub fn dome_color(up: f64) -> Rgb {
  lerp(
    srgb_to_linear(HORIZON),
    srgb_to_linear(ZENITH),
    pow(smoothstep(0.0, 1.0, up), DOME_DEEPENING),
  )
}
