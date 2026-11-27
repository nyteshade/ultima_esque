//! How much a flash of lightning lights the world. Mirrors `renderer/weather/flash-light.js`.

use world::js_number::max;

use crate::lighting::{SKY_GAIN, SUN_INTENSITY};

/// A flash at its brightest takes the light, and the haze, this share of the way from what
/// is already there to a clear noon's. A flash is bright against the light it falls on: at
/// night it lifts the land to half a noon's light, under a storm's dark day it more than
/// doubles the light, and as the light already there nears a clear noon's it adds less and
/// less. It never reaches a clear noon, so a picture that holds a clear noon's light
/// without clipping holds a flash's too. Same value as `FLASH_LIFT` in flash-light.js.
pub const FLASH_LIFT: f64 = 0.5;

/// A clear noon's light on a surface that faces up, counted in shares of a clear noon's
/// sky light: the sun at its full share (1), counted as sky light by the two lights'
/// strengths, and the sky at its full share (1; `Daylight::ambient` is a share of midday).
/// Same value as `CLEAR_NOON_LIGHT` in flash-light.js.
pub const CLEAR_NOON_LIGHT: f64 = SUN_INTENSITY / SKY_GAIN + 1.0;

/// The sky light a flash adds, as a share of a clear noon's sky light, 0 or more:
/// [`FLASH_LIFT`] of what the light already there lacks of a clear noon's, times how bright
/// the flash is (`flash`, 0–1). `sun_level` and `sky_level` are the sunlight (or moonlight)
/// and the sky light before the flash, as shares of a clear noon. Mirrors `flashSky`.
#[must_use]
pub fn flash_sky(flash: f64, sun_level: f64, sky_level: f64) -> f64 {
  let already = sun_level * (SUN_INTENSITY / SKY_GAIN) + sky_level;

  flash * FLASH_LIFT * max(0.0, CLEAR_NOON_LIGHT - already)
}
