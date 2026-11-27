//! What a frame draws of the weather of a run.

use render::{Camera, CloudSky, SceneAir, SceneBolt, SceneFalling, SceneSmoke, SceneWeather};
use rules::color::{Rgb, lerp};
use rules::weather::{
  AURORA_SHOWS_FROM, aurora_strength, bolt_glow, bow_glow, bow_strength, cloud_edge_for,
  cloud_layer_height, cloud_shadow_reach, cloud_shadow_strength, cloud_tiles, cloud_tint,
  streak_lean,
};
use world::Manifest;
use world::js_number::min;

use super::weather_run::WeatherRun;

/// White light, which tints nothing.
const WHITE: Rgb = [1.0, 1.0, 1.0];

/// A colour by each of its parts: `color` lit by `light`.
fn times(color: Rgb, light: Rgb) -> Rgb {
  [0, 1, 2].map(|part| color[part] * light[part])
}

/// The colour of the light that falls on the underside of the clouds: white, but warmed
/// toward the low sun's own colour as the glow of sunrise or sunset comes on (`dusk` of
/// the daylight), as far as the clouds are broken enough to let the sun under them (`gray`,
/// 0–1). `light` is the colour of the sun's light; only its hue is taken, not how bright
/// it is, which the clouds' tint already has. The browser version's clouds stay gray at
/// dusk; this is the first step past it.
fn sunset_warmth(light: Rgb, dusk: f64, gray: f64) -> Rgb {
  let brightest = light.iter().copied().fold(0.0, f64::max);
  let hue = if brightest > 0.0 {
    light.map(|part| part / brightest)
  } else {
    WHITE
  };

  lerp(WHITE, hue, dusk * (1.0 - gray))
}

impl WeatherRun {
  /// What a frame draws of this weather, as the last step left it, under `air` and seen by
  /// `camera`, over the world `manifest` describes (the cloud layer hangs above its sea and
  /// its pattern fits its map), with `smoke` rising from the chimneys near. With
  /// `--no-weather` nothing is drawn but the clock.
  ///
  /// The clouds are lit by the daylight and, for the moment of a flash, by the lightning
  /// as well, as the sky's light is; the drops are no brighter than the light round them.
  /// Under the sea the clouds and the lights of the sky are not drawn, though the clouds'
  /// shadows still fall.
  #[must_use]
  pub fn scene<'run>(
    &'run self,
    air: &SceneAir,
    camera: &Camera,
    manifest: &Manifest,
    smoke: SceneSmoke<'run>,
  ) -> SceneWeather<'run> {
    if !self.drawn {
      return SceneWeather {
        seconds: self.seconds,
        ..SceneWeather::NONE
      };
    }

    let tile = manifest.tile_size_meters;
    let sea_height = manifest.sea_level * tile;
    let daylight = &air.daylight;
    let day = daylight.day;
    let conditions = &self.conditions;
    // Under a roof or under the sea the sky is out of sight: the flash is seen but not the
    // bolt, and no bow, aurora or shooting star.
    let hidden = air.under_sea || self.at.is_some_and(|at| at.under_roof);
    let freezing = self.at.is_some_and(|at| at.freezing);
    let latitude = self.at.map_or(0.0, |at| at.latitude);
    // A flash lights the clouds and the rain as it lights the sky.
    let lit = min(1.0, air.air.dim + self.flash);
    let bolt = bolt_glow(if hidden { 0.0 } else { self.flash });
    let bow = bow_glow(bow_strength(
      self.showers,
      conditions.sun,
      day,
      daylight.sun[1],
      hidden || freezing,
    ));
    let aurora = aurora_strength(day, conditions.cover, latitude, hidden);

    SceneWeather {
      seconds: self.seconds,
      clouds: CloudSky {
        edge: cloud_edge_for(conditions.cover),
        below: times(
          cloud_tint(conditions.gray, lit),
          sunset_warmth(daylight.light_color, daylight.dusk, conditions.gray),
        ),
        above: times(
          cloud_tint(0.0, lit),
          sunset_warmth(daylight.light_color, daylight.dusk, 0.0),
        ),
        tiles: cloud_tiles(
          f64::from(manifest.width_tiles) * tile,
          f64::from(manifest.height_tiles) * tile,
        ),
        height_meters: cloud_layer_height(sea_height),
        shadow_strength: cloud_shadow_strength(day, conditions.gray),
        shadow_reach: cloud_shadow_reach(daylight.light_direction),
        // A cloud is seen through a window too; only from under the sea is none.
        shown: !air.under_sea,
      },
      falling: (self.falling.amount > 0.0 && !self.drops.is_empty()).then(|| SceneFalling {
        look: self.falling.kind.look(),
        drops: &self.drops,
        // The rule's yaw turns the other way about the upright from the camera's bearing:
        // three.js turns a camera toward the west as its yaw grows.
        lean: streak_lean(-camera.yaw(), conditions.wind),
        light: [lit; 3],
      }),
      bolt: self
        .strike
        .as_ref()
        .filter(|_| bolt.visible)
        .map(|strike| SceneBolt {
          bolt: &strike.bolt,
          foot: strike.foot,
          opacity: bolt.opacity,
        }),
      bow: if bow.visible { bow.opacity } else { 0.0 },
      aurora: if aurora > AURORA_SHOWS_FROM {
        aurora
      } else {
        0.0
      },
      shooting_star: self.star.filter(|star| star.visible),
      smoke,
      wetness: self.wetness,
    }
  }
}
