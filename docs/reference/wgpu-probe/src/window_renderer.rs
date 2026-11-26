//! A wgpu surface on a winit window, and the per-frame work of drawing to it.

use std::sync::Arc;

use winit::dpi::PhysicalSize;
use winit::event_loop::OwnedDisplayHandle;
use winit::window::Window;

use crate::gpu::Gpu;
use crate::probe_error::ProbeError;
use crate::triangle::Triangle;

/// Frames the presentation queue may hold ahead of the display. 2 is wgpu's own default and
/// the most Metal accepts (it allows 1 to 2); 1 lowers input lag at the cost of a stall
/// whenever a frame runs long.
const MAXIMUM_FRAME_LATENCY: u32 = 2;

/// Smallest width or height a surface can be configured with, in physical pixels. A minimized
/// window reports 0, which wgpu rejects.
const MINIMUM_SURFACE_EXTENT: u32 = 1;

/// Draws to one window.
pub struct WindowRenderer {
  /// Kept so the surface can be recreated if it is lost.
  instance: wgpu::Instance,
  /// What frames are presented to. `'static` because it owns a clone of the `Arc<Window>`.
  surface: wgpu::Surface<'static>,
  /// The surface's current size, format and present mode.
  config: wgpu::SurfaceConfiguration,
  /// The device that draws.
  gpu: Gpu,
  /// What is drawn.
  triangle: Triangle,
  /// The window the surface belongs to.
  window: Arc<Window>,
}

impl WindowRenderer {
  /// Create a surface for `window`, pick a GPU that can present to it and configure it.
  /// `vsync` chooses between waiting for the display and presenting as soon as possible.
  ///
  /// # Errors
  /// [`ProbeError::CreateSurface`], [`ProbeError::SurfaceUnsupported`], any error of
  /// [`Gpu::request`], or [`ProbeError::Gpu`] if wgpu rejected the configuration.
  pub async fn new(
    display: OwnedDisplayHandle,
    window: Arc<Window>,
    vsync: bool,
  ) -> Result<Self, ProbeError> {
    // The display handle goes to the instance once; surfaces made from it only need a window.
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
      Box::new(display),
    ));
    // Safe because the surface takes an `Arc` clone and so keeps the window alive itself.
    let surface = instance
      .create_surface(window.clone())
      .map_err(ProbeError::CreateSurface)?;
    let gpu = Gpu::request(&instance, Some(&surface)).await?;

    let capabilities = surface.get_capabilities(&gpu.adapter);
    // Prefer a format that encodes to sRGB on write, so the shader's output is linear.
    let format = capabilities
      .formats
      .iter()
      .copied()
      .find(wgpu::TextureFormat::is_srgb)
      .or_else(|| capabilities.formats.first().copied())
      .ok_or_else(|| ProbeError::SurfaceUnsupported {
        adapter: gpu.adapter.get_info().name,
      })?;

    let size = window.inner_size();
    let config = wgpu::SurfaceConfiguration {
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
      format,
      // `Auto` is standard sRGB output. Wide gamut and HDR are an explicit choice from
      // `capabilities.format_capabilities`.
      color_space: wgpu::SurfaceColorSpace::Auto,
      width: size.width.max(MINIMUM_SURFACE_EXTENT),
      height: size.height.max(MINIMUM_SURFACE_EXTENT),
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

    let triangle = Triangle::new(&gpu.device, format);
    gpu.check_errors()?;

    let renderer = Self {
      instance,
      surface,
      config,
      gpu,
      triangle,
      window,
    };
    renderer.print_info(&capabilities);

    Ok(renderer)
  }

  /// Print the GPU, what the surface supports and what it was configured with.
  fn print_info(&self, capabilities: &wgpu::SurfaceCapabilities) {
    self.gpu.print_info();
    println!("surface present modes: {:?}", capabilities.present_modes);
    println!("surface alpha modes:   {:?}", capabilities.alpha_modes);
    for entry in &capabilities.format_capabilities {
      println!(
        "surface format {:?}: {:?}",
        entry.format, entry.color_spaces
      );
    }

    // On Metal this must run on the main thread, which is where winit calls us.
    println!(
      "display hdr info: {:?}",
      self.surface.display_hdr_info(&self.gpu.adapter)
    );
    println!(
      "configured: {:?} {}x{} requested present mode {:?}",
      self.config.format, self.config.width, self.config.height, self.config.present_mode
    );
  }

  /// The window this renderer draws to.
  #[must_use]
  pub fn window(&self) -> &Window {
    &self.window
  }

  /// Match the surface to the window's new size, in physical pixels. Call on
  /// `WindowEvent::Resized`. A zero size (a minimized window) is ignored.
  pub fn resize(&mut self, size: PhysicalSize<u32>) {
    if size.width < MINIMUM_SURFACE_EXTENT || size.height < MINIMUM_SURFACE_EXTENT {
      return;
    }

    self.config.width = size.width;
    self.config.height = size.height;
    self.surface.configure(&self.gpu.device, &self.config);
  }

  /// Draw and present one frame. Returns `true` if a frame reached the screen, `false` if this
  /// frame was skipped (window hidden, or the surface had to be reconfigured first).
  ///
  /// # Errors
  /// [`ProbeError::CreateSurface`] if a lost surface cannot be recreated, or
  /// [`ProbeError::Gpu`] if wgpu reported an error while drawing.
  pub fn render(&mut self) -> Result<bool, ProbeError> {
    let frame = match self.surface.get_current_texture() {
      wgpu::CurrentSurfaceTexture::Success(frame) => frame,
      // Still usable, but the surface no longer matches the window. Present nothing this
      // time and reconfigure for the next frame.
      wgpu::CurrentSurfaceTexture::Suboptimal(frame) => {
        drop(frame);
        self.surface.configure(&self.gpu.device, &self.config);

        return self.gpu.check_errors().map(|()| false);
      }
      wgpu::CurrentSurfaceTexture::Outdated => {
        self.surface.configure(&self.gpu.device, &self.config);

        return self.gpu.check_errors().map(|()| false);
      }
      // Nothing to draw to right now: the window is hidden or covered, or the compositor was
      // slow. Skip the frame.
      wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
        return Ok(false);
      }
      wgpu::CurrentSurfaceTexture::Lost => {
        self.surface = self
          .instance
          .create_surface(self.window.clone())
          .map_err(ProbeError::CreateSurface)?;
        self.surface.configure(&self.gpu.device, &self.config);

        return self.gpu.check_errors().map(|()| false);
      }
      // Returned instead of a panic because `Gpu` installed an uncaptured-error handler; the
      // handler holds the message.
      wgpu::CurrentSurfaceTexture::Validation => {
        return self.gpu.check_errors().map(|()| false);
      }
    };

    let view = frame
      .texture
      .create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = self
      .gpu
      .device
      .create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("window frame"),
      });
    self.triangle.draw(&mut encoder, &view, None);
    self.gpu.queue.submit([encoder.finish()]);

    self.window.pre_present_notify();
    self.gpu.queue.present(frame);

    self.gpu.check_errors().map(|()| true)
  }
}
