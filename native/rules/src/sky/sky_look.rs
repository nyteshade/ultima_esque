//! What the sky shows at one moment.

use super::sky_shape::{BODY_DISTANCE, RADIUS_METERS};
use crate::color::{Rgb, lerp, scale, srgb_to_linear};
use crate::daylight::Daylight;

/// Colour of the whole sky under heavy cloud, and of the haze that goes with it. Same
/// value as `OVERCAST_COLOR` in sky.js.
pub const OVERCAST: [u8; 3] = [0x99, 0xa2, 0xaa];

/// The dome is this bright in the dead of night, and full day adds the second. Same
/// values as `0.03 + 0.97 * daylight.day` in sky.js.
const DOME_NIGHT: f64 = 0.03;
/// See [`DOME_NIGHT`].
const DOME_DAY: f64 = 0.97;

/// Colour the dome is tinted toward at sunrise and sunset. Same value as `warm` in sky.js.
const WARM: [u8; 3] = [0xff, 0xc7, 0x9a];

/// How far the glow of sunrise or sunset at its strongest tints the dome. Same value as
/// `daylight.dusk * 0.55`.
const WARMTH: f64 = 0.55;

/// Stars fainter than this are not drawn. Same value as `stars.material.opacity > 0.01`.
const FAINTEST_STARS: f64 = 0.01;

/// The veil of overcast is this bright in the dead of night, and full day adds the
/// second. Same values as `0.06 + 0.94 * daylight.day`.
const VEIL_NIGHT: f64 = 0.06;
/// See [`VEIL_NIGHT`].
const VEIL_DAY: f64 = 0.94;

/// A veil thinner than this is not drawn. Same value as `gray > 0.01`.
const THINNEST_VEIL: f64 = 0.01;

/// Under cloud heavier than this the haze at the horizon is drawn in front of the veil.
/// Same value as `gray > 0.3`.
const HAZE_IN_FRONT_FROM: f64 = 0.3;

/// Cloud at or beyond this hides the sun and the moon. Same value as `gray < 0.4`.
const BODIES_HIDDEN_FROM: f64 = 0.4;

/// The sun's disc is drawn until its direction is this far below level. Same value as
/// `daylight.sun.y > -0.06`.
const SUN_GONE_BELOW: f64 = -0.06;

/// Strength of the sun's glow by day, and what the glow of sunrise or sunset adds. Same
/// values as `0.55 + 0.45 * daylight.dusk`.
const GLOW_BY_DAY: f64 = 0.55;
/// See [`GLOW_BY_DAY`].
const GLOW_AT_DUSK: f64 = 0.45;

/// What the sky shows at one moment. Colours are linear. Mirrors what `update` in
/// `renderer/sky.js` sets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkyLook {
  /// What the day sky's own colours are multiplied by: dark at night, warm at dusk.
  pub dome_tint: Rgb,
  /// How strongly the night sky and its stars show over the dome, 0–1.
  pub star_opacity: f64,
  /// Whether the night sky is drawn at all.
  pub stars_visible: bool,
  /// Colour of the ring of haze at the horizon: the colour the distance fades to.
  pub band_color: Rgb,
  /// Whether the haze is drawn in front of the veil of overcast instead of behind it.
  pub band_in_front: bool,
  /// How much of the sky the veil of overcast hides, 0–1.
  pub veil_opacity: f64,
  /// Colour of the veil.
  pub veil_color: Rgb,
  /// Whether the veil is drawn at all.
  pub veil_visible: bool,
  /// Whether the sun's disc and its glow are drawn.
  pub sun_visible: bool,
  /// Where the sun's disc is, in meters from the eye: x east, y up, z south.
  pub sun_at: [f64; 3],
  /// Colour of the glow round the sun.
  pub glow_color: Rgb,
  /// Strength of the glow, 0–1.
  pub glow_opacity: f64,
  /// Whether the moon is drawn.
  pub moon_visible: bool,
  /// Where the moon is, in meters from the eye.
  pub moon_at: [f64; 3],
}

impl SkyLook {
  /// The sky under `light`, when it is `gray` overcast (0–1) and the distance fades to
  /// `haze`.
  #[must_use]
  pub fn of(light: &Daylight, gray: f64, haze: Rgb) -> Self {
    let brightness = DOME_NIGHT + DOME_DAY * light.day;
    let star_opacity = (1.0 - light.day) * (1.0 - gray);
    let body_meters = RADIUS_METERS * BODY_DISTANCE;
    let clear_enough = gray < BODIES_HIDDEN_FROM;

    Self {
      dome_tint: scale(
        lerp([1.0; 3], srgb_to_linear(WARM), light.dusk * WARMTH),
        brightness,
      ),
      star_opacity,
      stars_visible: star_opacity > FAINTEST_STARS,
      band_color: haze,
      band_in_front: gray > HAZE_IN_FRONT_FROM,
      veil_opacity: gray,
      veil_color: scale(srgb_to_linear(OVERCAST), VEIL_NIGHT + VEIL_DAY * light.day),
      veil_visible: gray > THINNEST_VEIL,
      sun_visible: light.sun[1] > SUN_GONE_BELOW && clear_enough,
      sun_at: light.sun.map(|part| part * body_meters),
      glow_color: light.light_color,
      glow_opacity: (GLOW_BY_DAY + GLOW_AT_DUSK * light.dusk) * (1.0 - gray),
      moon_visible: light.moon[1] > 0.0 && clear_enough,
      moon_at: light.moon.map(|part| part * body_meters),
    }
  }
}
