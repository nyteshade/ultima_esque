//! What the shaders of the water and of the shore are told each frame.

use rules::color::Rgb;

use super::sea_figures::SeaFigures;
use crate::camera::Camera;
use crate::narrow::narrow;
use crate::scene::SceneWater;

/// The sea of one frame, laid out exactly as the uniform buffer stores it. The fields and
/// their order must match `Sea` in sea.wgsl, where each is described.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct SeaValues {
  /// The tide, the lapping's phase, how strongly the small waves tilt the surface and how
  /// rough it is to light.
  state: [f32; 4],
  /// The phase of each of the swell's three waves, then an unused 0.
  swell_phase: [f32; 4],
  /// How far the small waves have drifted, across and up, then where the middle of the
  /// drawn surface is, east and south of the camera.
  waves: [f32; 4],
  /// How far each pattern of the seabed's net of light has drifted.
  caustic_drift: [f32; 4],
  /// The sky's colour, which the water takes at a glancing angle, then an unused 0.
  sky: [f32; 4],
}

impl SeaValues {
  /// The sea `figures` describes as `water` has it now, seen from `camera` under a sky
  /// whose haze is `sky`.
  pub(super) fn of(
    figures: &SeaFigures,
    water: &SceneWater<'_>,
    camera: &Camera,
    sky: Rgb,
  ) -> Self {
    let [first, second, third] = figures.swell_phases(water.seconds);
    let [drift_across, drift_up] = figures.wave_drift(water.seconds);
    let [offset_east, offset_south] = figures.grid_offset(camera);
    let [red, green, blue] = sky;

    Self {
      state: [
        narrow(water.tide_meters),
        narrow(SeaFigures::lap_phase(water.seconds)),
        narrow(water.surface.wave_strength),
        narrow(water.surface.sheen),
      ],
      swell_phase: [narrow(first), narrow(second), narrow(third), 0.0],
      waves: [
        narrow(drift_across),
        narrow(drift_up),
        narrow(offset_east),
        narrow(offset_south),
      ],
      caustic_drift: SeaFigures::caustic_drift(water.seconds).map(narrow),
      sky: [narrow(red), narrow(green), narrow(blue), 0.0],
    }
  }
}
