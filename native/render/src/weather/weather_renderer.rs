//! Everything of the weather that is drawn, and the order it is drawn in.

use rules::daylight::Daylight;

use super::aurora_renderer::AuroraRenderer;
use super::bolt_renderer::BoltRenderer;
use super::bow_renderer::BowRenderer;
use super::cloud_renderer::CloudRenderer;
use super::meteor_renderer::MeteorRenderer;
use super::precipitation_renderer::PrecipitationRenderer;
use super::scene_weather::SceneWeather;
use super::smoke_renderer::SmokeRenderer;
use super::weather_group::WeatherGroup;
use crate::camera::Camera;
use crate::gpu::Gpu;
use crate::scene::FrameUniform;

/// Which of the lights in the sky a frame shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct SkyLights {
  /// The cloud layer.
  clouds: bool,
  /// The rainbow.
  bow: bool,
  /// The aurora.
  aurora: bool,
  /// A shooting star.
  star: bool,
}

/// The weather on the GPU: the clouds, rain and snow, the bolt, the rainbow, the aurora,
/// shooting stars and chimney smoke, each with its own pipeline, sharing what they are
/// told each frame. The clouds' shadows are not here: every lit surface reads them from
/// the frame's group (`scene/lit.wgsl`).
pub(crate) struct WeatherRenderer {
  /// What every pipeline here is told each frame, and the aurora's rays.
  group: WeatherGroup,
  /// The cloud layer.
  clouds: CloudRenderer,
  /// Rain, snow and blown dust.
  precipitation: PrecipitationRenderer,
  /// The bolt of a strike.
  bolt: BoltRenderer,
  /// The rainbow.
  bow: BowRenderer,
  /// The aurora.
  aurora: AuroraRenderer,
  /// Shooting stars.
  meteor: MeteorRenderer,
  /// Chimney smoke.
  smoke: SmokeRenderer,
  /// What the frame last prepared shows of the sky.
  lights: SkyLights,
}

impl WeatherRenderer {
  /// Builds every pipeline of the weather, each reading `frame`'s group as group 0 and the
  /// weather's own as group 1.
  pub(crate) fn new(gpu: &Gpu, frame: &FrameUniform) -> Self {
    let device = &gpu.device;
    let group = WeatherGroup::new(gpu);
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      label: Some("weather pipeline layout"),
      bind_group_layouts: &[Some(&frame.layout), Some(&group.layout)],
      immediate_size: 0,
    });

    Self {
      clouds: CloudRenderer::new(device, &layout),
      precipitation: PrecipitationRenderer::new(gpu, &layout),
      bolt: BoltRenderer::new(gpu, &layout),
      bow: BowRenderer::new(device, &layout),
      aurora: AuroraRenderer::new(device, &layout),
      meteor: MeteorRenderer::new(device, &layout),
      smoke: SmokeRenderer::new(gpu, &layout),
      group,
      lights: SkyLights::default(),
    }
  }

  /// Gets the weather of the next frame ready: sends what it shows, seen from `camera`
  /// under `daylight` on a map `map_meters` wide and deep, to the GPU. Returns how many
  /// drops and puffs of smoke it draws.
  pub(crate) fn prepare(
    &mut self,
    gpu: &Gpu,
    weather: &SceneWeather<'_>,
    camera: &Camera,
    daylight: &Daylight,
    map_meters: (f64, f64),
  ) -> u32 {
    self.lights = SkyLights {
      // A layer that hides nothing anywhere is not drawn: no texel is thicker than 1.
      clouds: weather.clouds.shown && weather.clouds.edge < 1.0,
      bow: weather.bow > 0.0,
      aurora: weather.aurora > 0.0,
      star: weather.shooting_star.is_some_and(|star| star.visible),
    };
    self.group.write(&gpu.queue, weather, camera, daylight);
    self
      .precipitation
      .prepare(gpu, weather.falling.as_ref(), camera, map_meters);
    self
      .bolt
      .prepare(gpu, weather.bolt.as_ref(), camera, map_meters);
    self.smoke.prepare(gpu, &weather.smoke, camera, map_meters);

    self.precipitation.count() + self.smoke.count()
  }

  /// Draws the lights that pass across the sky into `pass`, after the sky and before
  /// anything is laid over it: the aurora and shooting stars, furthest off, then the bolt
  /// and the rainbow, as the browser version orders them (`renderOrder` -6, -3 and -2).
  /// Each is light added to the picture and hidden by the land in front of it. `pass` must
  /// have the frame's group bound as group 0.
  pub(crate) fn draw_sky(&self, pass: &mut wgpu::RenderPass<'_>) {
    pass.set_bind_group(1, &self.group.bind_group, &[]);

    if self.lights.aurora {
      self.aurora.draw(pass);
    }

    if self.lights.star {
      self.meteor.draw(pass);
    }

    self.bolt.draw(pass);

    if self.lights.bow {
      self.bow.draw(pass);
    }
  }

  /// Draws what is laid over the picture into `pass`, after everything solid and the
  /// water: the cloud layer, which lies over the lights of the sky and, seen from above,
  /// over the sea; then the smoke; then the rain, nearest the eye of all. None of them
  /// writes depth, so the water, drawn earlier, does not hide them. `pass` must have the
  /// frame's group bound as group 0.
  pub(crate) fn draw_over(&self, pass: &mut wgpu::RenderPass<'_>) {
    pass.set_bind_group(1, &self.group.bind_group, &[]);

    if self.lights.clouds {
      self.clouds.draw(pass);
    }

    self.smoke.draw(pass);
    self.precipitation.draw(pass);
  }
}
