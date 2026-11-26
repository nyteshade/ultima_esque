//! Every star of the night sky.

use std::f64::consts::PI;

use world::js_number::{acos, sin};
use world::rng::Mulberry32;

use super::sky_shape::{STAR_PICTURE_HEIGHT, STAR_PICTURE_WIDTH};
use super::star::Star;

/// How many stars there are. Same value as the `5200` in `createStarTexture`.
pub const STAR_COUNT: usize = 5200;

/// Seed of the generator the stars are drawn from. Same value as `mulberry32(31337)`.
const SEED: u32 = 31337;

/// Share of the stars that crowd into a band across the sky. Same value as
/// `rng() < 0.35`.
const BANDED_SHARE: f64 = 0.35;

/// The band's middle is this far down the picture, as a share of its height; it sways
/// this much either way once round the sky; and a star strays up to half the third from
/// it. Same values as `0.28 + 0.1 * Math.sin(…) + 0.06 * (rng() - 0.5)`.
const BAND_MIDDLE: f64 = 0.28;
/// See [`BAND_MIDDLE`].
const BAND_SWAY: f64 = 0.1;
/// See [`BAND_MIDDLE`].
const BAND_WIDTH: f64 = 0.06;

/// Half, for centring a drawn number on zero. Same value as `rng() - 0.5`.
const HALF: f64 = 0.5;

/// A full turn is this many times pi, in radians. Same value as `Math.PI * 2`.
const PIS_IN_A_TURN: f64 = 2.0;

/// A star brighter than this is painted twice as wide and tall. Same value as
/// `bright > 0.985`.
const BIG_FROM: f64 = 0.985;

/// Hue of the bluest star, in degrees, and how far toward violet the others reach. Same
/// values as `200 + rng() * 50`.
const HUE_FROM: f64 = 200.0;
/// See [`HUE_FROM`].
const HUE_SPAN: f64 = 50.0;

/// Saturation of every star. Same value as the `40%` in the stars' `hsl()` colour.
const SATURATION: f64 = 0.4;

/// Lightness of the dimmest star, in hundredths, and what the brightest adds. Same values
/// as `55 + bright * 45`.
const LIGHTNESS_FROM: f64 = 55.0;
/// See [`LIGHTNESS_FROM`].
const LIGHTNESS_SPAN: f64 = 45.0;

/// How strongly the dimmest star is painted, and what the brightest adds. Same values as
/// `0.35 + 0.65 * bright`.
const OPACITY_FROM: f64 = 0.35;
/// See [`OPACITY_FROM`].
const OPACITY_SPAN: f64 = 0.65;

/// Every star, in the order `createStarTexture` in `renderer/sky.js` paints them: the same
/// stars in the same places every time. About a third crowd into a faint band; the rest
/// are spread evenly over the sky above the horizon.
///
/// A star's height goes through `Math.sin` or `Math.acos`, so it can differ from
/// JavaScript's in the last place.
#[must_use]
pub fn star_field() -> Vec<Star> {
  let mut rng = Mulberry32::new(SEED);

  (0..STAR_COUNT)
    .map(|_| {
      let banded = rng.next_f64() < BANDED_SHARE;
      let x = rng.next_f64() * STAR_PICTURE_WIDTH;
      let y = if banded {
        STAR_PICTURE_HEIGHT
          * (BAND_MIDDLE
            + BAND_SWAY * sin(x / STAR_PICTURE_WIDTH * PI * PIS_IN_A_TURN)
            + BAND_WIDTH * (rng.next_f64() - HALF))
      } else {
        acos(rng.next_f64()) / PI * STAR_PICTURE_HEIGHT
      };
      let bright = rng.next_f64();

      Star {
        x,
        y,
        size: if bright > BIG_FROM { 2.0 } else { 1.0 },
        hue: HUE_FROM + rng.next_f64() * HUE_SPAN,
        saturation: SATURATION,
        lightness: LIGHTNESS_FROM + bright * LIGHTNESS_SPAN,
        opacity: OPACITY_FROM + OPACITY_SPAN * bright,
      }
    })
    .collect()
}
