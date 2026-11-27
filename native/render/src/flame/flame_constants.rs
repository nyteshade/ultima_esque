//! The figures a flame is drawn with. flame.wgsl reads them as WGSL `const` lines.

use crate::shader_source::WgslConstant;

/// How long the clock that flames flicker by runs before it starts again, in seconds: ten
/// minutes, long enough that no one sees a flame repeat itself, and short enough that the
/// clock keeps its hundredths of a second as a single-precision float.
pub(crate) const FLAME_CLOCK_SECONDS: f64 = 600.0;

/// How far the card a flame is drawn on reaches round the flame, as shares of the flame's
/// height: to each side, below its foot and above its tip. The glow round a flame, the
/// light it throws into the smoky air of a room, fills the card's reach.
const CARD_REACH: [f32; 3] = [0.9, 0.35, 0.6];

/// How fast the flame's licks rise, in flame heights a second: a candle's flame is a
/// few centimeters tall and its flicker climbs it several times a second.
const RISE_RATE: f32 = 2.6;

/// How bright a flame is at its heart, in the picture's light: a flame's brightness is
/// that of its hot soot, about the same for a candle and a log fire (both near 10,000
/// candelas a square meter), so every flame shares it and a larger fire is only larger.
/// This shows a flame's heart nearly white once the tone curve has had it, its body
/// yellow and orange, against a room lit to a few tenths.
const BRIGHTNESS: f32 = 4.5;

/// How strong the glow round a flame is, as a share of the flame's own brightness at its
/// heart.
const GLOW_SHARE: f32 = 0.04;

/// The colours of a flame from its heart out, as light, linear red, green and blue: white
/// heat at the heart, yellow, orange, and the dull red of the tips. Read off photographs of
/// candle and wood flames, whose hottest part is near white and whose tips cool to red.
const HEART: [f32; 3] = [1.0, 0.92, 0.72];
/// See [`HEART`].
const YELLOW: [f32; 3] = [1.0, 0.62, 0.16];
/// See [`HEART`].
const ORANGE: [f32; 3] = [0.95, 0.30, 0.05];
/// See [`HEART`].
const TIPS: [f32; 3] = [0.55, 0.10, 0.02];

/// The figures flame.wgsl needs, as WGSL `const` lines.
pub(super) fn flame_constants() -> Vec<WgslConstant> {
  vec![
    WgslConstant::Vec3("FLAME_CARD_REACH", CARD_REACH),
    WgslConstant::F32("FLAME_RISE_RATE", RISE_RATE),
    WgslConstant::F32("FLAME_BRIGHTNESS", BRIGHTNESS),
    WgslConstant::F32("FLAME_GLOW_SHARE", GLOW_SHARE),
    WgslConstant::Vec3("FLAME_HEART", HEART),
    WgslConstant::Vec3("FLAME_YELLOW", YELLOW),
    WgslConstant::Vec3("FLAME_ORANGE", ORANGE),
    WgslConstant::Vec3("FLAME_TIPS", TIPS),
  ]
}
