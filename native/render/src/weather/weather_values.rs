//! What the weather's shaders are told each frame.

use rules::color::{Rgb, scale, srgb_to_linear};
use rules::daylight::Daylight;
use rules::weather::{RAY_SLIDE, curtain_glow};

use super::scene_weather::SceneWeather;
use crate::camera::Camera;
use crate::narrow::narrow;

/// Colour of a bolt of lightning, as sRGB bytes. Same value as the colour of the bolt's
/// material in bolt.js.
const BOLT_COLOR: [u8; 3] = [0xe8, 0xec, 0xff];

/// Colour of chimney smoke, as sRGB bytes. Same value as the colour of the smoke's material
/// in interiors/smoke.js.
const SMOKE_COLOR: [u8; 3] = [0xb9, 0xb6, 0xb2];

/// Three values and a fourth, as the four floats a WGSL `vec4` holds.
fn with([x, y, z]: [f64; 3], fourth: f64) -> [f32; 4] {
  [narrow(x), narrow(y), narrow(z), narrow(fourth)]
}

/// A colour by each of its parts: `color` lit by `light`.
fn times(color: Rgb, light: Rgb) -> Rgb {
  [0, 1, 2].map(|part| color[part] * light[part])
}

/// The weather of one frame, laid out exactly as the uniform buffer stores it. The fields
/// and their order must match `Weather` in weather.wgsl, where each is described.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct WeatherValues {
  /// The cloud map's tint seen from below, then an unused 0.
  cloud_below: [f32; 4],
  /// The same seen from above, then an unused 0.
  cloud_above: [f32; 4],
  /// A drop's colour as the light leaves it, then how much it hides.
  drop_color: [f32; 4],
  /// A drop's width and length, then the cosine and sine of the streaks' lean.
  drop_shape: [f32; 4],
  /// The bolt's light, then an unused 0.
  bolt: [f32; 4],
  /// Toward the middle of the rainbow, then its opacity.
  bow: [f32; 4],
  /// Each curtain's glow, then how far the rays have slid.
  aurora: [f32; 4],
  /// The streak's middle relative to the camera's place, then its opacity.
  star_place: [f32; 4],
  /// The way the streak runs, then an unused 0.
  star_path: [f32; 4],
  /// The smoke's colour, then how solid a puff is through its middle.
  smoke: [f32; 4],
}

impl WeatherValues {
  /// The values of `weather` seen from `camera` under `daylight`.
  pub(super) fn of(weather: &SceneWeather<'_>, camera: &Camera, daylight: &Daylight) -> Self {
    let falling = weather.falling.as_ref();
    let (drop_color, drop_shape) = falling.map_or(([0.0; 4], [0.0; 4]), |falling| {
      let look = falling.look;

      (
        with(
          times(srgb_to_linear(look.color), falling.light),
          look.opacity,
        ),
        [
          look.width,
          look.length,
          falling.lean.cos(),
          falling.lean.sin(),
        ]
        .map(narrow),
      )
    });
    let bolt = weather.bolt.map_or(0.0, |bolt| bolt.opacity);
    let [sun_east, sun_up, sun_south] = daylight.sun;
    // The three curtains of `CURTAINS`, counted from 0 as the rule counts them.
    let glows = [0_u32, 1, 2].map(|index| curtain_glow(weather.aurora, weather.seconds, index));
    let (star_place, star_path) =
      weather
        .shooting_star
        .filter(|star| star.visible)
        .map_or(([0.0; 4], [0.0; 4]), |star| {
          let eye = [
            camera.east_meters,
            camera.height_meters,
            camera.south_meters,
          ];
          let [east, up, south] = star.place(eye);
          let [run_east, run_up, run_south] = star.path;
          let run = (run_east * run_east + run_up * run_up + run_south * run_south).sqrt();
          let along = if run > 0.0 {
            [run_east / run, run_up / run, run_south / run]
          } else {
            [0.0; 3]
          };

          (
            with(
              [east - camera.east_meters, up, south - camera.south_meters],
              star.opacity,
            ),
            with(along, 0.0),
          )
        });

    Self {
      cloud_below: with(weather.clouds.below, 0.0),
      cloud_above: with(weather.clouds.above, 0.0),
      drop_color,
      drop_shape,
      bolt: with(scale(srgb_to_linear(BOLT_COLOR), bolt), 0.0),
      bow: with([-sun_east, -sun_up, -sun_south], weather.bow),
      aurora: [
        narrow(glows[0]),
        narrow(glows[1]),
        narrow(glows[2]),
        narrow((weather.seconds * RAY_SLIDE).rem_euclid(1.0)),
      ],
      star_place,
      star_path,
      smoke: with(srgb_to_linear(SMOKE_COLOR), weather.smoke.opacity),
    }
  }
}
