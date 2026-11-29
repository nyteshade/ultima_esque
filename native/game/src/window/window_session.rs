//! The window with everything that draws into it.

use std::sync::Arc;

use render::{Gpu, PassTimer, Scene, WindowSurface};
use winit::dpi::PhysicalSize;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Fullscreen, Window};
use world::World;

use super::fitted_render_scale::fitted_render_scale;
use crate::game_error::GameError;
use crate::gates::GateSight;
use crate::hud::GameHud;
use crate::land::{Land, MoverTurns, new_scene};
use crate::lights::RoomLights;
use crate::options::Options;
use crate::weather::{ChimneySmoke, HearthSmoke, WeatherRun};

/// Title-bar text of the window.
const WINDOW_TITLE: &str = "Overland";

/// An open window, the GPU device that presents to it, its surface, and the scene drawn there.
pub(super) struct WindowSession {
  /// The window.
  pub(super) window: Arc<Window>,
  /// The device that draws.
  pub(super) gpu: Gpu,
  /// What frames are presented to.
  pub(super) surface: WindowSurface<Arc<Window>>,
  /// What is drawn.
  pub(super) scene: Scene,
  /// The doors, sails and lamps of the land, turned for each frame.
  pub(super) movers: MoverTurns,
  /// The gates at the waystones as each frame sees them.
  pub(super) gates: GateSight,
  /// Times each frame's pass on the GPU, where the GPU can.
  pub(super) timer: Option<PassTimer>,
  /// The weather, settled where the first frame is seen from; `None` before it.
  pub(super) weather: Option<WeatherRun>,
  /// The smoke of the chimneys near the camera.
  pub(super) smoke: ChimneySmoke,
  /// The smoke of the fires inside the rooms near the camera.
  pub(super) hearths: HearthSmoke,
  /// The lamps and the rooms near the camera.
  pub(super) lights: RoomLights,
  /// The text on screen: the readout, the help line and the steadiness.
  pub(super) hud: GameHud,
  /// The share of the screen's size the player chose to draw the picture at, or `None` for
  /// at most 0.85 of it, or as much as a 4K panel shows if that is less
  /// (`fitted_render_scale`), found again as the window changes.
  pub(super) render_scale: Option<f64>,
}

impl WindowSession {
  /// Opens the window the options ask for (borderless fullscreen unless `--windowed`), and
  /// builds the surface and the scene for `world` with `land` on it (`shared_land`: the land
  /// the avatar is stopped by). The window is asked to come to the front and take the
  /// keyboard. The cursor is not touched here: it is taken once the window is told it has
  /// the keyboard (`app/mouse.rs`), never before.
  ///
  /// # Errors
  ///
  /// [`GameError::CreateWindow`] or [`GameError::Render`].
  pub(super) fn open(
    event_loop: &ActiveEventLoop,
    options: &Options,
    world: Arc<World>,
    land: Option<Arc<Land>>,
  ) -> Result<Self, GameError> {
    let mut attributes = Window::default_attributes().with_title(WINDOW_TITLE);

    if options.windowed {
      if let Some((width, height)) = options.size {
        attributes = attributes.with_inner_size(PhysicalSize::new(width, height));
      }
    } else {
      // `None` is the monitor the window opens on. Borderless keeps the desktop's own
      // resolution, and on macOS it leaves task switching working, which exclusive
      // fullscreen does not.
      attributes = attributes.with_fullscreen(Some(Fullscreen::Borderless(None)));
    }

    // Hides the menu bar and Dock in borderless fullscreen on macOS.
    #[cfg(target_os = "macos")]
    let attributes = {
      use winit::platform::macos::WindowAttributesExtMacOS;

      attributes.with_borderless_game(!options.windowed)
    };

    let window = Arc::new(
      event_loop
        .create_window(attributes)
        .map_err(GameError::CreateWindow)?,
    );

    // A program started from a terminal does not always open as the active one, and its
    // window then lies behind the terminal's with the keyboard still the terminal's. Where
    // the platform refuses this too, the window says it has no focus and the mouse is left
    // alone until it has.
    window.focus_window();

    let size = window.inner_size();
    let (gpu, surface) = WindowSurface::open(
      event_loop.owned_display_handle(),
      Arc::clone(&window),
      size.width,
      size.height,
      options.vsync,
    )?;
    let movers = MoverTurns::new(land.clone());
    let smoke = ChimneySmoke::new(land.clone());
    let hearths = HearthSmoke::new(land.clone());
    let lights = RoomLights::new(land.clone());
    let gates = GateSight::new(&world, land.clone());
    let mut scene = new_scene(&gpu, &world, surface.shape(), &options.land, land)?;
    let render_scale = options.land.render_scale;

    if render_scale.is_none() {
      scene.set_render_scale(&gpu, fitted_render_scale(surface.shape()))?;
    }
    let timer = PassTimer::new(&gpu);
    let hud = GameHud::new(&world, gpu.backend_name());

    println!("gpu: {}", gpu.describe());
    println!("surface: {}", surface.describe());

    Ok(Self {
      window,
      gpu,
      surface,
      scene,
      movers,
      gates,
      timer,
      weather: None,
      smoke,
      hearths,
      lights,
      hud,
      render_scale,
    })
  }

  /// Shows the text on screen as it now stands, sized for the scale of the monitor the
  /// window is on (2 on a Retina display), as the browser version's page sizes its own.
  pub(super) fn show_hud(&mut self) {
    let panels = self.hud.panels();

    self
      .scene
      .show_text(&self.gpu, &panels, self.window.scale_factor());
  }

  /// Follows the window to a new size, in physical pixels. Also called after a change of
  /// scale factor and on entering or leaving fullscreen.
  ///
  /// # Errors
  ///
  /// [`GameError::Render`] if wgpu rejected the new size.
  pub(super) fn resize(&mut self, size: PhysicalSize<u32>) -> Result<(), GameError> {
    self.surface.resize(&self.gpu, size.width, size.height)?;
    self.scene.resize(&self.gpu, self.surface.shape())?;

    if self.render_scale.is_none() {
      self
        .scene
        .set_render_scale(&self.gpu, fitted_render_scale(self.surface.shape()))?;
    }
    // The panels stand in the picture's corners and are sized by the monitor's scale.
    self.show_hud();

    Ok(())
  }
}
