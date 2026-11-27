//! A window's surface, and presenting frames to it.

use super::submit_frame::{Handing, submit_frame};
use super::warm_up::warm_up;
use std::time::{Duration, Instant};

use super::window_frame::WindowFrame;
use crate::gpu::Gpu;
use crate::pass_timer::PassTimer;
use crate::render_error::RenderError;
use crate::scene::{Scene, TargetShape};

/// Frames the presentation queue may hold ahead of the display. 2 is wgpu's own default and
/// the most Metal accepts (it allows 1 to 2); 1 lowers input lag at the cost of a stall
/// whenever a frame runs long.
const MAXIMUM_FRAME_LATENCY: u32 = 2;

/// Smallest width or height a surface can be configured with, in physical pixels. A minimized
/// window reports 0, which wgpu rejects.
const MINIMUM_SURFACE_EXTENT: u32 = 1;

/// The surface of one window. `W` is the window, held so the surface can be made again if the
/// system takes it away; for winit it is an `Arc<Window>`.
pub struct WindowSurface<W> {
  /// Kept so the surface can be recreated if it is lost.
  instance: wgpu::Instance,
  /// What frames are presented to. `'static` because it owns a clone of the window handle.
  surface: wgpu::Surface<'static>,
  /// The surface's current size, format and present mode.
  config: wgpu::SurfaceConfiguration,
  /// The window the surface belongs to.
  window: W,
}

impl<W: wgpu::DisplayAndWindowHandle + Clone + 'static> WindowSurface<W> {
  /// Creates a surface for `window`, opens a GPU device that can present to it and configures
  /// the surface at `width` by `height` physical pixels. `display` is the window system's
  /// handle (winit's `OwnedDisplayHandle`). With `vsync` each frame waits for the display;
  /// without, frames are presented as soon as they are drawn.
  ///
  /// On macOS this must be called on the main thread, which is where winit calls from.
  ///
  /// # Errors
  ///
  /// [`RenderError::CreateSurface`], [`RenderError::SurfaceUnsupported`],
  /// [`RenderError::NoAdapter`], [`RenderError::NoDevice`], or [`RenderError::Gpu`] if wgpu
  /// rejected the configuration.
  pub fn open(
    display: impl wgpu::wgt::WgpuHasDisplayHandle,
    window: W,
    width: u32,
    height: u32,
    vsync: bool,
  ) -> Result<(Gpu, Self), RenderError> {
    // The display handle goes to the instance once; surfaces made from it only need a window.
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
      Box::new(display),
    ));
    // Safe because the surface takes a clone of the handle and so keeps the window alive.
    let surface = instance
      .create_surface(window.clone())
      .map_err(RenderError::CreateSurface)?;
    let gpu = Gpu::request(&instance, Some(&surface))?;

    let capabilities = surface.get_capabilities(&gpu.adapter);
    // Prefer a format that encodes to sRGB on write, so the shaders' output is linear.
    let format = capabilities
      .formats
      .iter()
      .copied()
      .find(wgpu::TextureFormat::is_srgb)
      .or_else(|| capabilities.formats.first().copied())
      .ok_or_else(|| RenderError::SurfaceUnsupported {
        adapter: gpu.adapter.get_info().name,
      })?;
    let config = wgpu::SurfaceConfiguration {
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
      format,
      // `Auto` is standard sRGB output. Wide gamut and HDR are an explicit choice (phase 3).
      color_space: wgpu::SurfaceColorSpace::Auto,
      width: width.max(MINIMUM_SURFACE_EXTENT),
      height: height.max(MINIMUM_SURFACE_EXTENT),
      // The `Auto*` modes fall back to whatever the surface supports, so they work everywhere.
      present_mode: if vsync {
        wgpu::PresentMode::AutoVsync
      } else {
        wgpu::PresentMode::AutoNoVsync
      },
      desired_maximum_frame_latency: MAXIMUM_FRAME_LATENCY,
      alpha_mode: wgpu::CompositeAlphaMode::Auto,
      view_formats: vec![],
    };

    surface.configure(&gpu.device, &config);
    gpu.check_errors()?;

    Ok((
      gpu,
      Self {
        instance,
        surface,
        config,
        window,
      },
    ))
  }

  /// The size and format a scene needs to draw into this surface.
  #[must_use]
  pub fn shape(&self) -> TargetShape {
    TargetShape {
      format: self.config.format,
      width: self.config.width,
      height: self.config.height,
    }
  }

  /// One line saying what the surface was configured with.
  #[must_use]
  pub fn describe(&self) -> String {
    format!(
      "{:?} {}x{}, present mode {:?}",
      self.config.format, self.config.width, self.config.height, self.config.present_mode
    )
  }

  /// Matches the surface to the window's new size, in physical pixels. A zero size (a
  /// minimized window) is ignored. Resize the scene to [`WindowSurface::shape`] afterwards.
  ///
  /// # Errors
  ///
  /// [`RenderError::Gpu`] if wgpu rejected the new size.
  pub fn resize(&mut self, gpu: &Gpu, width: u32, height: u32) -> Result<(), RenderError> {
    if width < MINIMUM_SURFACE_EXTENT || height < MINIMUM_SURFACE_EXTENT {
      return Ok(());
    }

    self.config.width = width;
    self.config.height = height;
    self.surface.configure(&gpu.device, &self.config);

    gpu.check_errors()
  }

  /// Takes the next frame to draw into from the display, or `None` if there is nothing to
  /// draw to this time: the window is hidden, or the surface had to be configured again
  /// first. With vsync on, this is where the wait for the display happens.
  ///
  /// # Errors
  ///
  /// [`RenderError::CreateSurface`] if a lost surface cannot be recreated, or
  /// [`RenderError::Gpu`] if wgpu reported an error.
  pub fn acquire(&mut self, gpu: &Gpu) -> Result<Option<WindowFrame>, RenderError> {
    let texture = match self.surface.get_current_texture() {
      wgpu::CurrentSurfaceTexture::Success(texture) => texture,
      // Still usable, but the surface no longer matches the window. Present nothing this
      // time and configure again for the next frame.
      wgpu::CurrentSurfaceTexture::Suboptimal(texture) => {
        drop(texture);
        self.surface.configure(&gpu.device, &self.config);

        return gpu.check_errors().map(|()| None);
      }
      wgpu::CurrentSurfaceTexture::Outdated => {
        self.surface.configure(&gpu.device, &self.config);

        return gpu.check_errors().map(|()| None);
      }
      // Nothing to draw to right now: the window is hidden or covered, or the compositor was
      // slow. Skip the frame.
      wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
        return Ok(None);
      }
      wgpu::CurrentSurfaceTexture::Lost => {
        self.surface = self
          .instance
          .create_surface(self.window.clone())
          .map_err(RenderError::CreateSurface)?;
        self.surface.configure(&gpu.device, &self.config);

        return gpu.check_errors().map(|()| None);
      }
      // Returned instead of a panic because `Gpu` installed an uncaptured-error handler; the
      // handler holds the message.
      wgpu::CurrentSurfaceTexture::Validation => {
        return gpu.check_errors().map(|()| None);
      }
    };

    Ok(Some(WindowFrame {
      view: texture
        .texture
        .create_view(&wgpu::TextureViewDescriptor::default()),
      texture,
    }))
  }

  /// Draws `scene`, as last prepared, into `frame` a few times without showing it, waiting
  /// for the GPU after each, so that the frames that follow find it up to speed
  /// (`WARM_UP_DRAWS`). For the window's first view, before it is presented: the picture a
  /// player first sees is then followed by frames at their ordinary pace.
  ///
  /// # Errors
  ///
  /// [`RenderError::GpuWait`], or [`RenderError::Gpu`] if wgpu reported an error.
  pub fn warm_up(&self, gpu: &Gpu, scene: &Scene, frame: &WindowFrame) -> Result<(), RenderError> {
    warm_up(gpu, scene, &frame.view)
  }

  /// Draws `scene`, as last prepared, into `frame` and hands it to the display, timing the
  /// pass if a `timer` is given. `before_present` runs just before the hand-over (winit's
  /// `Window::pre_present_notify`).
  ///
  /// # Errors
  ///
  /// [`RenderError::Gpu`] if wgpu reported an error while drawing.
  pub fn present(
    &self,
    gpu: &Gpu,
    scene: &Scene,
    frame: WindowFrame,
    timer: Option<&mut PassTimer>,
    before_present: impl FnOnce(),
  ) -> Result<(), RenderError> {
    submit_frame(gpu, scene, &frame.view, timer, Handing::Whole);
    before_present();
    gpu.queue.present(frame.texture);

    gpu.check_errors()
  }

  /// Draws `scene`, as last prepared, and shows it: every pass but the last is handed to
  /// the GPU first, then the display is asked for a frame to draw into, and the last pass,
  /// the picture for the screen, is drawn into it and shown. The GPU works on the frame
  /// while the display hands one over, instead of waiting for it, so a frame shown late
  /// costs the next one less. With `warm` (the window's first view) the frame is drawn a
  /// few more times first, unshown (`WARM_UP_DRAWS`). Each part is timed if a `timer` is
  /// given. `before_present` runs just before the hand-over (winit's
  /// `Window::pre_present_notify`).
  ///
  /// Returns how long the display took to hand over a frame to draw into, or `None` if it
  /// gave nothing (`WindowSurface::acquire`): the work is then done and nothing is shown.
  ///
  /// # Errors
  ///
  /// As [`WindowSurface::acquire`], [`RenderError::GpuWait`] while warming up, or
  /// [`RenderError::Gpu`] if wgpu reported an error while drawing.
  pub fn draw_and_present(
    &mut self,
    gpu: &Gpu,
    scene: &Scene,
    mut timer: Option<&mut PassTimer>,
    warm: bool,
    before_present: impl FnOnce(),
  ) -> Result<Option<Duration>, RenderError> {
    let slot = timer.as_mut().and_then(|timer| timer.reserve(gpu));
    let encoder = || {
      gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
          label: Some("frame"),
        })
    };
    let asked;
    let shown;

    {
      let timing = timer
        .as_deref()
        .zip(slot)
        .and_then(|(timer, slot)| timer.timing(slot));
      let mut picture = encoder();

      scene.draw_picture(&mut picture, timing.as_ref(), &mut |_| {});
      gpu.queue.submit([picture.finish()]);
      asked = Instant::now();

      let frame = self.acquire(gpu)?;
      let waited = asked.elapsed();

      shown = match frame {
        Some(frame) => {
          if warm {
            warm_up(gpu, scene, &frame.view)?;
          }

          let mut output = encoder();

          scene.draw_output(&mut output, &frame.view, timing.as_ref());
          gpu.queue.submit([output.finish()]);
          before_present();
          gpu.queue.present(frame.texture);

          Some(waited)
        }
        None => None,
      };
    }

    if let Some((timer, slot)) = timer.zip(slot) {
      timer.submitted(gpu, slot);
    }

    gpu.check_errors()?;

    Ok(shown)
  }
}
