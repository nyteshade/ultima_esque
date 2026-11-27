//! What a frame shows of the rain, snow or dust round the eye.

use rules::color::Rgb;
use rules::weather::{FallLook, ShownDrop};

/// The drops or flakes of one frame, as `rules::weather::Rainfall` placed them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneFalling<'frame> {
  /// How the kind that falls looks: its size, colour and opacity.
  pub look: FallLook,
  /// Every drop that shows, in meters east, up and south, round the eye. They need not be
  /// wrapped onto the map: each is drawn at its copy nearest the camera.
  pub drops: &'frame [ShownDrop],
  /// How far a streak's top leans about the line of sight, in radians
  /// (`rules::weather::streak_lean`).
  pub lean: f64,
  /// How much of the daylight reaches the drops, as what their own colour is multiplied
  /// by, in linear light: the drops are not lit as a surface is, but they are no brighter
  /// than the light round them, so rain is gray at night.
  pub light: Rgb,
}
