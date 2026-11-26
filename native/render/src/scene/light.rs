//! The light a surface sends back, from the strengths `rules::lighting` gives the lights.

use std::f64::consts::PI;

use rules::color::scale;
use rules::lighting::Lights;

use super::scene_air::SceneAir;

/// The light of one frame, in linear red, green and blue: each is what a matt white surface
/// sends back toward the eye, which is the light's colour times its strength over pi, as
/// three.js lights a `MeshStandardMaterial` that is not metal (`BRDF_Lambert`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Light {
  /// From the sun, or the moon at night, on a surface facing it.
  pub(crate) sun: [f64; 3],
  /// From the sky, on a surface that faces up.
  pub(crate) sky: [f64; 3],
  /// From the ground, on a surface that faces down.
  pub(crate) ground: [f64; 3],
}

impl Light {
  /// The light under `air`: the browser version's two lights, set as its `setLight` sets
  /// them from the hour and the weather, and from the sea when the camera is under it.
  pub(crate) fn under(air: &SceneAir) -> Self {
    let lights = Lights::set(air.light_color, air.air.sun_level, air.air.sky_level);

    Self {
      sun: scale(lights.sun_color, lights.sun_intensity / PI),
      sky: scale(lights.sky_color, lights.sky_intensity / PI),
      ground: scale(lights.ground_color, lights.sky_intensity / PI),
    }
  }
}
