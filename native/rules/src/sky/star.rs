//! One star, as the browser version paints it.

use std::f64::consts::PI;

use world::js_number::{cos, sin};

use super::sky_shape::{STAR_PICTURE_HEIGHT, STAR_PICTURE_WIDTH};
use crate::color::{Rgb, hsl_to_linear};

/// Degrees in a full turn of the colour wheel, for a hue given in degrees.
const HUE_DEGREES: f64 = 360.0;

/// Lightness is given in hundredths.
const PERCENT: f64 = 100.0;

/// A full turn is this many times pi, in radians.
const PIS_IN_A_TURN: f64 = 2.0;

/// One star of the night sky, as `createStarTexture` in `renderer/sky.js` paints it on a
/// picture that wraps once round the sky.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Star {
  /// Pixels from the picture's left edge, 0 up to its width. The picture's width is a
  /// full turn of the compass.
  pub x: f64,
  /// Pixels from the picture's top edge, which is the zenith; its height is straight down.
  pub y: f64,
  /// Width and height of the star, in pixels: 1, or 2 for the brightest few.
  pub size: f64,
  /// Hue of its colour, in degrees round the colour wheel: 200 to 250, blue-white.
  pub hue: f64,
  /// Saturation of its colour, 0–1.
  pub saturation: f64,
  /// Lightness of its colour, in hundredths: 55 to 100.
  pub lightness: f64,
  /// How strongly it is painted over the night sky, 0–1.
  pub opacity: f64,
}

impl Star {
  /// Unit vector from the eye toward the star: x east, y up, z south. The picture is laid
  /// on the inside of a sphere as three.js lays a texture on a `SphereGeometry`.
  #[must_use]
  pub fn direction(&self) -> [f64; 3] {
    let around = self.x / STAR_PICTURE_WIDTH * PI * PIS_IN_A_TURN;
    let down = self.y / STAR_PICTURE_HEIGHT * PI;

    [-cos(around) * sin(down), cos(down), sin(around) * sin(down)]
  }

  /// The star's linear colour.
  #[must_use]
  pub fn color(&self) -> Rgb {
    hsl_to_linear(
      self.hue / HUE_DEGREES,
      self.saturation,
      self.lightness / PERCENT,
    )
  }
}
