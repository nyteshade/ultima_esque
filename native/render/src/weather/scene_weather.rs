//! Everything a frame shows of the weather.

use rules::weather::ShootingStar;

use super::cloud_sky::CloudSky;
use super::scene_bolt::SceneBolt;
use super::scene_falling::SceneFalling;
use super::scene_smoke::SceneSmoke;

/// The weather as one frame shows it: the clouds and their shadows, what falls, the lights
/// that pass across the sky, chimney smoke and how wet the ground is. Each part is answered
/// by `rules::weather` (or `rules::interiors` for the smoke); whoever asks for a frame
/// gathers them here, and the window, a screenshot and a bench all hand the same parts in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneWeather<'frame> {
  /// The weather's clock, in seconds: how far the wind has carried the clouds
  /// (`rules::weather::cloud_lookup`) and where the aurora is in its rippling. Any length
  /// of time; each is brought within one turn or repeat before it is narrowed for the GPU.
  pub seconds: f64,
  /// The cloud layer and its shadows.
  pub clouds: CloudSky,
  /// Rain, snow or blown dust round the eye; `None` when nothing falls or the sky is out
  /// of sight.
  pub falling: Option<SceneFalling<'frame>>,
  /// The bolt of the last strike while its flash shows; `None` otherwise.
  pub bolt: Option<SceneBolt<'frame>>,
  /// How much of its light the rainbow adds, 0 for none (`rules::weather::bow_glow`). It
  /// stands opposite the sun, which the frame's daylight gives.
  pub bow: f64,
  /// How bright the aurora is, 0 for none (`rules::weather::aurora_strength`).
  pub aurora: f64,
  /// The shooting star crossing the sky, if one is (`rules::weather::ShootingStars`).
  pub shooting_star: Option<ShootingStar>,
  /// Chimney smoke.
  pub smoke: SceneSmoke<'frame>,
  /// How wet the ground is, 0 dry to 1 soaked (`rules::wet_ground::wetness_after`).
  pub wetness: f64,
}

impl SceneWeather<'_> {
  /// No weather: no cloud, nothing falling, nothing in the sky, dry ground. What a model
  /// looked at alone is drawn under.
  pub const NONE: SceneWeather<'static> = SceneWeather {
    seconds: 0.0,
    clouds: CloudSky::NONE,
    falling: None,
    bolt: None,
    bow: 0.0,
    aurora: 0.0,
    shooting_star: None,
    smoke: SceneSmoke::NONE,
    wetness: 0.0,
  };
}
