//! The glass that carries a flame behind it, and window panes: how dark the glass is and
//! how strongly it glows for the time of day. Mirrors `renderer/models/lamp-glow.js`,
//! and what `lightLamps` in `renderer/models/glass.js` does with it.

use crate::color::{Rgb, lerp, srgb_to_linear};

/// The colour of lamp glass by day, as sRGB bytes. Same colour as `GLASS_DAY` in
/// lamp-glow.js: `#27384a`.
pub const GLASS_DAY: [u8; 3] = [0x27, 0x38, 0x4a];

/// The colour of lamp glass by night, as sRGB bytes. Same colour as `GLASS_NIGHT` in
/// lamp-glow.js: `#3a2c1c`.
pub const GLASS_NIGHT: [u8; 3] = [0x3a, 0x2c, 0x1c];

/// The colour of the flame behind the glass, as sRGB bytes. Same colour as `FLAME` in
/// lamp-glow.js: `#ffc46a`.
pub const FLAME: [u8; 3] = [0xff, 0xc4, 0x6a];

/// How strongly a lamp glows in full dark. Same value as `LAMP_FULL` in lamp-glow.js.
pub const LAMP_FULL: f64 = 1.6;

/// How much of its glow a window loses once the whole household is abed. Same value as
/// `WINDOW_ABED_LOSS` in lamp-glow.js.
pub const WINDOW_ABED_LOSS: f64 = 0.8;

/// Says how strongly a lamp glows: 0 in full daylight, [`LAMP_FULL`] in full dark. `day`
/// is how much daylight there is, 0–1. This is the glow the people who work out of doors
/// go in by (`out_of_doors`).
pub fn lamp_glow(day: f64) -> f64 {
  (1.0 - day) * LAMP_FULL
}

/// Says how strongly a window pane glows with lamplight from inside. `glow` is what
/// [`lamp_glow`] gives and `asleep` how much of the settlement is abed, 0–1, from
/// `interiors::hours::abed`. Windows go dark in the small hours.
pub fn window_glow(glow: f64, asleep: f64) -> f64 {
  glow * (1.0 - WINDOW_ABED_LOSS * asleep)
}

/// The colour of lamp glass and of window panes, as linear light, for how much daylight
/// there is, 0–1: dark blue glass by day, warm by night. The sRGB curve goes through
/// `Math.pow`, so a channel can differ from JavaScript's in the last place.
pub fn glass_color(day: f64) -> Rgb {
  lerp(srgb_to_linear(GLASS_NIGHT), srgb_to_linear(GLASS_DAY), day)
}
