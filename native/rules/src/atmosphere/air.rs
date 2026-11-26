//! The light and the haze of one moment, under the weather.

use world::js_number::max;

use super::conditions::Conditions;
use crate::color::{Rgb, lerp, scale, srgb_to_linear};
use crate::daylight::Daylight;
use crate::sky::OVERCAST;

/// Things with their own colour are this bright in the dead of night, and full day adds
/// the second. Same values as `0.06 + 0.94 * light.day` in atmosphere.js.
const DIM_NIGHT: f64 = 0.06;
/// See [`DIM_NIGHT`].
const DIM_DAY: f64 = 0.94;

/// A flash of lightning at its brightest adds this many clear noons of sky light. Same
/// value as `air.flash * 3`.
const FLASH_SKY: f64 = 3.0;

/// How far a flash at its brightest pulls the haze toward its own colour. Same value as
/// `air.flash * 0.7`.
const FLASH_HAZE: f64 = 0.7;

/// Wind below this lifts no sand. Same value as `conditions.wind - 0.3`.
const DUST_FROM_WIND: f64 = 0.3;

/// Sand in the air per unit of wind above [`DUST_FROM_WIND`], in the driest country. Same
/// value as the `* 0.9`.
const DUST_GAIN: f64 = 0.9;

/// How far sand at its thickest pulls the haze toward its own colour. Same value as
/// `air.dust * 0.75`.
const DUST_HAZE: f64 = 0.75;

/// Colour a flash of lightning turns the haze. Same value as `flashWhite` in atmosphere.js.
const FLASH_WHITE: [u8; 3] = [0xdf, 0xe6, 0xff];

/// Colour the air takes on when the wind fills it with sand. Same value as `DUST_COLOR`
/// in atmosphere.js.
const DUST: [u8; 3] = [0xcd, 0xb9, 0x8c];

/// What the air does to the light at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Air {
  /// How bright the daylight is overall, from a little at night to 1 by day. Things that
  /// have their own colour, such as clouds, are scaled by it.
  pub dim: f64,
  /// Sunlight or moonlight right now, as a share of clear noon, after the weather.
  pub sun_level: f64,
  /// Sky light right now, as a share of clear noon.
  pub sky_level: f64,
  /// Colour of the horizon and of distant haze right now.
  pub haze: Rgb,
  /// How much blown sand is in the air, 0–1.
  pub dust: f64,
}

impl Air {
  /// The air under `light` and the weather's `conditions`. `flash` is how bright lightning
  /// is right now, 0–1, and `dry` how arid the country here is, 0–1. Mirrors what `advance`
  /// sets on `air`.
  #[must_use]
  pub fn under(light: &Daylight, conditions: &Conditions, flash: f64, dry: f64) -> Self {
    let dim = DIM_NIGHT + DIM_DAY * light.day;
    let dull_sky = scale(srgb_to_linear(OVERCAST), dim);
    // In dry country a rising wind lifts sand off the ground, and the air turns the colour
    // of it.
    let dust = max(0.0, conditions.wind - DUST_FROM_WIND) * dry * DUST_GAIN;
    let haze = lerp(
      lerp(
        lerp(light.horizon, dull_sky, conditions.gray),
        srgb_to_linear(FLASH_WHITE),
        flash * FLASH_HAZE,
      ),
      scale(srgb_to_linear(DUST), dim),
      dust * DUST_HAZE,
    );

    Self {
      dim,
      sun_level: light.light_level * conditions.sun,
      sky_level: light.ambient * conditions.ambient + flash * FLASH_SKY,
      haze,
      dust,
    }
  }
}
