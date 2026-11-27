//! Everything that is drawn in a frame.

use std::sync::Arc;

use models::LodChain;
use world::World;

use super::depth_buffer::DepthBuffer;
use super::frame_uniform::FrameUniform;
use super::hdr_target::HdrTarget;
use super::light_list::LightList;
use super::scene_frame::SceneFrame;
use super::scene_report::SceneReport;
use super::target_shape::TargetShape;
use crate::camera::{Camera, Frustum};
use crate::detail::{HazeClarity, ViewScale};
use crate::figure::FigureRenderer;
use crate::gate::GateRenderer;
use crate::gpu::Gpu;
use crate::grass::{GrassRenderer, GrassView};
use crate::overlay::{OverlayRenderer, TextPanel};
use crate::post::{BloomPass, OcclusionPass, OutputPass};
use crate::render_error::RenderError;
use crate::shadow::{ShadowMaps, shadow_cascades, shadow_reach};
use crate::sky::SkyRenderer;
use crate::terrain::TerrainRenderer;
use crate::things::ThingLevels;
use crate::things::{ModelId, SeenFrom, ThingSource, ThingsRenderer, ThingsView};
use crate::water::{SeaFigures, SeaGroup, WaterRenderer};
use crate::weather::{CloudMap, WeatherRenderer};

/// One world, ready to be drawn into a target of one shape. Each frame is
/// [`Scene::prepare`], then a draw by the target (`OffscreenTarget::draw` or
/// `WindowSurface::present`): a window and a picture file go through the same passes.
pub struct Scene {
  /// What every shader is told each frame.
  pub(super) frame: FrameUniform,
  /// The sun's shadow maps.
  pub(super) shadows: ShadowMaps,
  /// The frame's lamps and rooms.
  lights: LightList,
  /// The ground.
  pub(super) terrain: TerrainRenderer,
  /// What stands on the ground.
  pub(super) things: ThingsRenderer,
  /// Grass, wildflowers and crops round the avatar.
  pub(super) grass: GrassRenderer,
  /// The water's clock at the last frame prepared, in seconds: what a change of level of
  /// detail moves on by. `None` before the first frame.
  last_seconds: Option<f64>,
  /// The avatar.
  pub(super) figure: FigureRenderer,
  /// The sky.
  pub(super) sky: SkyRenderer,
  /// The gates of light at the waystones.
  pub(super) gates: GateRenderer,
  /// The sea of this world as plain numbers.
  sea_figures: SeaFigures,
  /// What the ground's and the water's shaders are told of the sea, and the textures both
  /// read.
  pub(super) sea: SeaGroup,
  /// The water's surface, a diver's bubbles and the rings on the water.
  pub(super) water: WaterRenderer,
  /// The clouds, rain and snow, lightning, the rainbow, the aurora, shooting stars and
  /// chimney smoke.
  pub(super) weather: WeatherRenderer,
  /// What the picture starts from where nothing is drawn: black, which the sky then covers,
  /// or the sea's own colour when the camera is under it.
  pub(super) backdrop: wgpu::Color,
  /// Whether the last frame prepared is seen from under the sea, where no sky is drawn.
  pub(super) under_sea: bool,
  /// Figures over the picture.
  pub(super) overlay: OverlayRenderer,
  /// The picture as light, before the tone curve.
  pub(super) picture: HdrTarget,
  /// Keeps near ground in front of far ground.
  pub(super) depth: DepthBuffer,
  /// Soft shadow where surfaces crowd together.
  pub(super) occlusion: OcclusionPass,
  /// The glow round what is very bright.
  pub(super) bloom: BloomPass,
  /// Brings the picture onto the screen.
  pub(super) output: OutputPass,
  /// The size and format of the target this scene draws into.
  pub(super) shape: TargetShape,
}

impl Scene {
  /// Makes the pipelines for drawing `world` into a target of `shape`, and starts the
  /// threads that build its ground. No ground is built yet. `things` says what stands in
  /// each chunk (`None` for bare ground); it is asked on those threads.
  ///
  /// # Errors
  ///
  /// [`RenderError::UnsupportedWorld`], [`RenderError::Rules`] or [`RenderError::World`]
  /// when the world is not one this renderer draws, [`RenderError::ChunkBuilderStopped`], or
  /// [`RenderError::Gpu`] if wgpu rejected a pipeline.
  pub fn new(
    gpu: &Gpu,
    world: Arc<World>,
    shape: TargetShape,
    things: Option<Arc<dyn ThingSource>>,
  ) -> Result<Self, RenderError> {
    let device = &gpu.device;
    let shadows = ShadowMaps::new(device);
    let sea_figures = SeaFigures::of(&world.manifest)?;
    let map_meters = sea_figures.map_meters;
    let clouds = CloudMap::new(gpu)?;
    let lights = LightList::new(device);
    let frame = FrameUniform::new(device, &gpu.queue, &shadows, &clouds, &lights, map_meters);
    let sea = SeaGroup::new(gpu)?;
    let size = (shape.width, shape.height);
    let figure = FigureRenderer::new(gpu, &frame, &shadows, map_meters)?;
    let water = WaterRenderer::new(gpu, &frame, &sea, &sea_figures)?;
    let grass = GrassRenderer::new(gpu, &world, &frame, map_meters, things.clone())?;
    let terrain = TerrainRenderer::new(gpu, world, &frame, &shadows, &sea, &sea_figures, things)?;
    let sky = SkyRenderer::new(gpu, &frame);
    let gates = GateRenderer::new(gpu, &frame);
    let weather = WeatherRenderer::new(gpu, &frame);
    let overlay = OverlayRenderer::new(gpu, &frame, shape.format);
    let picture = HdrTarget::new(device, shape.width, shape.height);
    let depth = DepthBuffer::new(device, shape.width, shape.height);
    let occlusion = OcclusionPass::new(device, &frame, &depth.view, size);
    let things = ThingsRenderer::new(
      gpu,
      &frame,
      &shadows,
      terrain.chunk_count(),
      ThingLevels::STOCK_DETAIL,
      (&depth.view, size),
    )?;
    let bloom = BloomPass::new(device, &picture.resolved, &occlusion.kept, size);
    let output = OutputPass::new(
      gpu,
      shape.format,
      &picture.resolved,
      &occlusion.kept,
      bloom.glow().unwrap_or(&occlusion.kept),
    );

    gpu.check_errors()?;

    Ok(Self {
      frame,
      shadows,
      lights,
      terrain,
      things,
      grass,
      last_seconds: None,
      figure,
      sky,
      gates,
      sea_figures,
      sea,
      water,
      weather,
      backdrop: wgpu::Color::BLACK,
      under_sea: false,
      overlay,
      picture,
      depth,
      occlusion,
      bloom,
      output,
      shape,
    })
  }

  /// Follows the target to a new size. `shape` comes from the same target the scene was made
  /// for, after it was resized.
  ///
  /// # Errors
  ///
  /// [`RenderError::Gpu`] if wgpu rejected a picture of the new size.
  pub fn resize(&mut self, gpu: &Gpu, shape: TargetShape) -> Result<(), RenderError> {
    if shape != self.shape {
      let device = &gpu.device;
      let size = (shape.width, shape.height);

      self.picture = HdrTarget::new(device, shape.width, shape.height);
      self.depth = DepthBuffer::new(device, shape.width, shape.height);
      self.occlusion.resize(device, &self.depth.view, size);
      self.things.resize(device, &self.depth.view, size);
      self
        .bloom
        .resize(device, &self.picture.resolved, &self.occlusion.kept, size);
      self.output.resize(
        device,
        &self.picture.resolved,
        &self.occlusion.kept,
        self.bloom.glow().unwrap_or(&self.occlusion.kept),
      );
      self.shape = shape;
    }

    gpu.check_errors()
  }

  /// Gets the next frame ready: takes in ground the builder has finished and orders what
  /// has come into view (waiting for all of it if the frame asks), poses the avatar, fits
  /// the shadow maps round what the camera looks at, chooses the chunks each view draws,
  /// places the rings and the bubbles on the water, and sends the camera, the light, the
  /// sky and the sea to the GPU.
  ///
  /// # Errors
  ///
  /// [`RenderError::OutsideWorld`] or [`RenderError::Rules`] when the world's grids do not
  /// hold what its manifest says, [`RenderError::ChunkBuilderStopped`], or
  /// [`RenderError::Gpu`] if wgpu rejected an upload.
  pub fn prepare(&mut self, gpu: &Gpu, frame: &SceneFrame<'_>) -> Result<SceneReport, RenderError> {
    let camera = frame.camera;
    let air = frame.air;
    let (mut report, ground) =
      self
        .terrain
        .take_in(gpu, camera, air.fog.far_meters, frame.ground)?;
    for (position, things) in self.terrain.take_things() {
      self.things.keep(gpu, position, things);
    }

    self.things.let_go(|position| self.terrain.holds(position));
    let (models, model_bytes) = self.things.models_held();

    report.models_held = u32::try_from(models).unwrap_or(u32::MAX);
    report.model_bytes = model_bytes;

    let (figure_triangles, span) =
      self
        .figure
        .prepare(gpu, camera, frame.figure, self.things.span(ground));
    // What the camera looks at: as far ahead as the camera rig keeps the avatar.
    let [ahead_east, ahead_up, ahead_south] =
      camera.forward().map(|part| part * air.view_distance_meters);
    let cascades = shadow_cascades(
      air.daylight.light_direction,
      [ahead_east, camera.height_meters + ahead_up, ahead_south],
      (camera.east_meters, camera.south_meters),
      shadow_reach(air.view_distance_meters),
      span,
      self.terrain.view_meters(),
      ShadowMaps::map_texels(),
    );

    report.triangles_drawn += figure_triangles
      + self
        .water
        .prepare(gpu, &self.sea_figures, camera, frame.water);
    let scale = ViewScale::new(
      f64::from(self.shape.height),
      Camera::field_of_view_radians(),
    );

    self.terrain.choose(
      &Frustum::new(camera, self.shape.aspect()),
      &cascades,
      &scale,
      camera.height_meters,
      &mut report,
    );
    let frustum = Frustum::new(camera, self.shape.aspect());
    let seconds = frame.water.seconds;
    // A clock that was set back, or a first frame, moves no change of level on.
    let since_last = self
      .last_seconds
      .map_or(0.0, |last| (seconds - last).max(0.0));

    self.last_seconds = Some(seconds);
    self.things.choose(
      gpu,
      self.terrain.placed(),
      frame.loose,
      &ThingsView {
        frustum: &frustum,
        cascades: &cascades,
        scale: &scale,
        haze: HazeClarity::of(&air.fog),
        camera: [
          camera.east_meters,
          camera.south_meters,
          camera.height_meters,
        ],
        map_meters: self.sea_figures.map_meters,
        chunk_meters: self.terrain.chunk_meters(),
        seconds: since_last,
        seen_from: SeenFrom::of(camera, self.shape.aspect()),
      },
      &mut report,
    );
    self.grass.prepare(
      gpu,
      &GrassView {
        focus: frame.grass,
        camera,
        frustum: &frustum,
        picture_height_pixels: f64::from(self.shape.height),
        aspect: self.shape.aspect(),
        readiness: frame.ground,
      },
      &mut report,
    )?;
    report.triangles_drawn +=
      self
        .gates
        .prepare(gpu, camera, frame.gates, self.sea_figures.map_meters);
    self.output.fade(&gpu.queue, frame.dark);
    self.sky.prepare(&gpu.queue, air);
    report.weather_drawn = self.weather.prepare(
      gpu,
      frame.weather,
      camera,
      &air.daylight,
      self.sea_figures.map_meters,
    );
    self
      .sea
      .write(&gpu.queue, &self.sea_figures, frame.water, camera, air);
    let counts = self.lights.write(
      &gpu.queue,
      [camera.east_meters, camera.south_meters],
      self.sea_figures.map_meters,
      frame.lamps,
      frame.rooms,
    );
    let (place, wind) = self.frame.write(
      &gpu.queue,
      camera,
      air,
      frame.weather,
      self.shape,
      seconds,
      counts,
    );

    self.shadows.write(&gpu.queue, &cascades, place, wind);
    self.under_sea = air.under_sea;
    self.backdrop = if air.under_sea {
      let [r, g, b] = air.haze_color;

      wgpu::Color { r, g, b, a: 1.0 }
    } else {
      wgpu::Color::BLACK
    };
    gpu.check_errors()?;

    Ok(report)
  }

  /// Replaces the panels of text shown over the picture, sized for a display of `scale`
  /// pixels per CSS pixel: the window's own scale factor, 2 on a Retina display. No panels
  /// shows nothing.
  pub fn show_text(&mut self, gpu: &Gpu, panels: &[TextPanel], scale: f64) {
    self
      .overlay
      .show(gpu, panels, self.shape.width, self.shape.height, scale);
  }

  /// How many copies of models, and how many triangles of them, the last frame drawn put
  /// into the picture once what the frame before hid was left out: read back from the GPU,
  /// blocking until it has finished. For a bench with no window, between frames; what a
  /// frame chose before culling is in its [`SceneReport`].
  ///
  /// # Errors
  ///
  /// Any error of waiting for the GPU or reading the counts back.
  pub fn kept_after_culling(&self, gpu: &Gpu) -> Result<(u64, u64), RenderError> {
    self.things.kept_after_culling(gpu)
  }

  /// Hands over a model for the frame's loose things to be drawn from
  /// (`SceneFrame::loose`), under the number they name it by. A number already taken keeps
  /// the model it has.
  ///
  /// # Errors
  ///
  /// [`RenderError::Gpu`] if wgpu rejected the upload.
  pub fn add_model(&mut self, gpu: &Gpu, id: ModelId, chain: &LodChain) -> Result<(), RenderError> {
    let store = self.things.store_mut();

    store.add(gpu, id, chain);
    store.pin(id);

    gpu.check_errors()
  }

  /// Sets how far off each level of detail of what stands on the land is kept: 1 changes
  /// level where the models were built to change, 2 keeps each level out to twice the
  /// distance (`ThingLevels::new`).
  pub fn set_detail(&mut self, detail: f64) {
    self.things.set_detail(detail);
  }
}
