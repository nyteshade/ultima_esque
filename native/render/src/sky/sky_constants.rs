//! The fixed figures of the sky, as its shaders read them.

use std::f64::consts::PI;

use rules::color::srgb_to_linear;
use rules::moon::MoonFace;
use rules::sky::sky_shape::{
  BAND_CENTER, BAND_HEIGHT, BAND_RADIUS, BODY_DISTANCE, DISC_COLOR, DISC_RADIUS, GLOW_RADIUS,
  GLOW_STOPS, HAZE_STOPS, MOON_SIDE, NIGHT_HORIZON, NIGHT_HORIZON_AT, NIGHT_ZENITH,
  STAR_PICTURE_WIDTH,
};
use rules::sky::{DOME_DEEPENING, HORIZON, ZENITH};

use crate::narrow::narrow;
use crate::shader_source::WgslConstant;
use crate::srgb::srgb_constants;

/// The largest value of a colour byte, which stands for full intensity.
const BYTE_MAX: f64 = 255.0;

/// A colour's three sRGB bytes as 0–1 each, still encoded: for a shader that blends colours
/// as a canvas does, before decoding them.
fn encoded(bytes: [u8; 3]) -> [f32; 3] {
  bytes.map(|byte| narrow(f64::from(byte) / BYTE_MAX))
}

/// A colour's three sRGB bytes as linear light.
fn linear(bytes: [u8; 3]) -> [f32; 3] {
  srgb_to_linear(bytes).map(narrow)
}

/// Every fixed figure the sky's shaders need, each written from the constant of
/// `rules::sky`, `rules::moon` or `rules::color` that the browser version's figure was
/// ported to. They go ahead of the shaders' text as WGSL `const` lines.
pub(super) fn sky_constants() -> Vec<WgslConstant> {
  let mut constants = srgb_constants();

  constants.extend([
    WgslConstant::F32("PI", narrow(PI)),
    WgslConstant::Vec3("SKY_HORIZON", linear(HORIZON)),
    WgslConstant::Vec3("SKY_ZENITH", linear(ZENITH)),
    WgslConstant::F32("SKY_DEEPENING", narrow(DOME_DEEPENING)),
    WgslConstant::Vec3("NIGHT_ZENITH_ENCODED", encoded(NIGHT_ZENITH)),
    WgslConstant::Vec3("NIGHT_HORIZON_ENCODED", encoded(NIGHT_HORIZON)),
    WgslConstant::F32("NIGHT_HORIZON_AT", narrow(NIGHT_HORIZON_AT)),
    WgslConstant::F32("BODY_DISTANCE", narrow(BODY_DISTANCE)),
    WgslConstant::F32("DISC_RADIUS", narrow(DISC_RADIUS)),
    WgslConstant::Vec3("DISC_COLOR", linear(DISC_COLOR)),
    WgslConstant::F32("GLOW_RADIUS", narrow(GLOW_RADIUS)),
    WgslConstant::Pairs("GLOW_STOPS", GLOW_STOPS.to_vec()),
    WgslConstant::F32("BAND_RADIUS", narrow(BAND_RADIUS)),
    WgslConstant::F32("BAND_HEIGHT", narrow(BAND_HEIGHT)),
    WgslConstant::F32("BAND_CENTER", narrow(BAND_CENTER)),
    WgslConstant::Pairs("HAZE_STOPS", HAZE_STOPS.to_vec()),
    WgslConstant::F32("MOON_SIDE", narrow(MOON_SIDE)),
    // The disc's radius as a share of half the picture it is painted on.
    WgslConstant::F32(
      "MOON_DISC_SHARE",
      narrow(MoonFace::RADIUS_PIXELS / (MoonFace::PICTURE_PIXELS * 0.5)),
    ),
    WgslConstant::Vec3("MOON_LIT_ENCODED", encoded(MoonFace::LIT)),
    WgslConstant::Vec3("MOON_SEA_ENCODED", encoded(MoonFace::SEA)),
    WgslConstant::F32("MOON_SEA_OPACITY", narrow(MoonFace::SEA_OPACITY)),
    WgslConstant::Triples("MOON_SEAS", MoonFace::SEAS.to_vec()),
    // The angle one texel of the browser version's star picture spans at the horizon, in
    // radians: a full turn over the picture's width.
    WgslConstant::F32("STAR_TEXEL_RADIANS", narrow(PI * 2.0 / STAR_PICTURE_WIDTH)),
  ]);

  constants
}
