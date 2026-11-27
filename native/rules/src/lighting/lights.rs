//! The sun's light and the sky's, as `setLight` in `renderer/lighting.js` sets them.

use world::js_number::min;

use crate::color::{Rgb, lerp, srgb_to_linear};

/// Sunlight on a clear day, as three.js counts a light's strength. Same value as
/// `SUN_INTENSITY` in lighting.js.
pub(crate) const SUN_INTENSITY: f64 = 3.4;

/// Sky light at a clear noon is this many times its share. Same value as `SKY_GAIN` in
/// lighting.js: open sky fills shadows in, so they are dim and blue, never black.
pub(crate) const SKY_GAIN: f64 = 1.3;

/// Colour of the sky's light at midday. Same value as `DAY_SKY` in lighting.js.
const DAY_SKY: [u8; 3] = [0xbc, 0xd6, 0xff];

/// Colour of the sky's light in the middle of the night. Same value as `NIGHT_SKY` in
/// lighting.js.
const NIGHT_SKY: [u8; 3] = [0x4a, 0x5f, 0x9a];

/// Colour of the light that comes up off the ground. Same value as the second colour of
/// the `HemisphereLight` in lighting.js.
const GROUND: [u8; 3] = [0x7a, 0x74, 0x5c];

/// The two lights of the world at one moment. Colours are linear; strengths are as
/// three.js counts them, so a matt surface facing a light of strength `s` and colour `c`
/// sends back its own colour times `c * s / pi`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lights {
  /// Colour of the sun's light, or the moon's at night.
  pub sun_color: Rgb,
  /// Its strength.
  pub sun_intensity: f64,
  /// Colour of the light from the sky, which reaches a surface that faces up.
  pub sky_color: Rgb,
  /// Colour of the light off the ground, which reaches a surface that faces down. A
  /// surface in between gets a blend of the two.
  pub ground_color: Rgb,
  /// Strength of the sky's light and of the ground's.
  pub sky_intensity: f64,
}

impl Lights {
  /// The lights for a sun or moon of `color`, with it and the sky at `sun_level` and
  /// `sky_level` shares of a clear noon. Mirrors `setLight`.
  #[must_use]
  pub fn set(color: Rgb, sun_level: f64, sky_level: f64) -> Self {
    Self {
      sun_color: color,
      sun_intensity: SUN_INTENSITY * sun_level,
      sky_color: lerp(
        srgb_to_linear(NIGHT_SKY),
        srgb_to_linear(DAY_SKY),
        min(1.0, sky_level),
      ),
      ground_color: srgb_to_linear(GROUND),
      sky_intensity: sky_level * SKY_GAIN,
    }
  }
}
