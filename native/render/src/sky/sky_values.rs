//! What the sky's shaders are told each frame.

use rules::color::scale;
use rules::daylight::Daylight;
use rules::moon::MoonFace;
use rules::sky::SkyLook;

use crate::narrow::narrow;

/// Three values and a fourth, as the four floats a WGSL `vec4` holds.
fn with([x, y, z]: [f64; 3], fourth: f64) -> [f32; 4] {
  [narrow(x), narrow(y), narrow(z), narrow(fourth)]
}

/// 1 for yes and 0 for no, as a shader reads a flag.
fn flag(yes: bool) -> f64 {
  if yes { 1.0 } else { 0.0 }
}

/// The sky of one frame, laid out exactly as the uniform buffer stores it. The fields and
/// their order must match `Sky` in sky.wgsl, where each is described.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct SkyValues {
  /// What the day sky is multiplied by, then how strongly the night sky shows over it.
  dome_tint: [f32; 4],
  /// Colour of the haze at the horizon, then 1 when it is drawn in front of the overcast.
  band: [f32; 4],
  /// Colour of the overcast, then how much of the sky it hides.
  veil: [f32; 4],
  /// Unit vector toward the sun, then 1 when the sun is shown.
  sun: [f32; 4],
  /// Colour of the sun's glow times its strength, then an unused 0.
  glow: [f32; 4],
  /// Unit vector toward the moon, then 1 when the moon is shown.
  moon: [f32; 4],
  /// The moon's face: half the width of the terminator's ellipse as a share of the disc's
  /// radius; 1 when the lit limb is on the right and -1 on the left; 1 for a crescent and 0
  /// for a gibbous moon; then an unused 0.
  moon_face: [f32; 4],
}

impl SkyValues {
  /// The sky that `look` describes, under `daylight`.
  pub(super) fn of(look: &SkyLook, daylight: &Daylight) -> Self {
    let face = MoonFace::at(daylight.moon_phase);

    Self {
      dome_tint: with(
        look.dome_tint,
        if look.stars_visible {
          look.star_opacity
        } else {
          0.0
        },
      ),
      band: with(look.band_color, flag(look.band_in_front)),
      veil: with(
        look.veil_color,
        if look.veil_visible {
          look.veil_opacity
        } else {
          0.0
        },
      ),
      sun: with(daylight.sun, flag(look.sun_visible)),
      glow: with(scale(look.glow_color, look.glow_opacity), 0.0),
      moon: with(daylight.moon, flag(look.moon_visible)),
      moon_face: [
        narrow(face.terminator_half_width / MoonFace::RADIUS_PIXELS),
        if face.limb_on_the_left { -1.0 } else { 1.0 },
        narrow(flag(face.is_crescent())),
        0.0,
      ],
    }
  }
}
