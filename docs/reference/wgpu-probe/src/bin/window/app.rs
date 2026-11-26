//! The window probe's state and its answers to winit's events.

use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, ElementState, KeyEvent, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use wgpu_probe::{ProbeError, WindowRenderer};

use crate::grab_cursor::grab_cursor;
use crate::options::Options;

/// Title-bar text of the probe's window.
const WINDOW_TITLE: &str = "wgpu probe";

/// Everything the window probe keeps between events.
pub(crate) struct App {
  /// What the command line asked for.
  options: Options,
  /// `None` until the event loop says windows can be created.
  renderer: Option<WindowRenderer>,
  /// The first failure inside an event callback. winit's callbacks return nothing, so it
  /// waits here until the loop has stopped.
  failure: Option<ProbeError>,
  /// When the first frame could be drawn.
  started: Instant,
  /// Frames that reached the screen.
  frames: u32,
  /// Sum of raw mouse motion, x then y, in the device's own units.
  mouse_motion: (f64, f64),
}

impl App {
  /// An app that has not yet opened its window.
  pub(crate) fn new(options: Options) -> Self {
    Self {
      options,
      renderer: None,
      failure: None,
      started: Instant::now(),
      frames: 0,
      mouse_motion: (0.0, 0.0),
    }
  }

  /// The outcome of the run, once the event loop has stopped.
  ///
  /// # Errors
  /// The first failure that happened inside an event callback.
  pub(crate) fn into_result(self) -> Result<(), ProbeError> {
    self.failure.map_or(Ok(()), Err)
  }

  /// Remember `error` (if it is the first) and stop the event loop.
  fn fail(&mut self, event_loop: &ActiveEventLoop, error: ProbeError) {
    self.failure.get_or_insert(error);
    event_loop.exit();
  }

  /// Open the window and build the renderer for it.
  fn create_renderer(&self, event_loop: &ActiveEventLoop) -> Result<WindowRenderer, ProbeError> {
    let attributes = Window::default_attributes().with_title(WINDOW_TITLE);
    // Hides the menu bar and Dock in borderless fullscreen on macOS.
    #[cfg(target_os = "macos")]
    let attributes = {
      use winit::platform::macos::WindowAttributesExtMacOS;
      attributes.with_borderless_game(true)
    };

    let window = Arc::new(
      event_loop
        .create_window(attributes)
        .map_err(ProbeError::CreateWindow)?,
    );
    if let Some(monitor) = window.current_monitor() {
      println!(
        "monitor: {:?} {}x{} scale {} refresh {:?} mHz",
        monitor.name(),
        monitor.size().width,
        monitor.size().height,
        monitor.scale_factor(),
        monitor.refresh_rate_millihertz()
      );
    }

    self.options.fullscreen.apply(&window);
    if self.options.grab_cursor {
      // The probe is still useful without the grab, so this failure is reported, not fatal.
      match grab_cursor(&window) {
        Ok(()) => println!("cursor grabbed"),
        Err(error) => println!("{error}"),
      }
    }

    pollster::block_on(WindowRenderer::new(
      event_loop.owned_display_handle(),
      window,
      self.options.vsync,
    ))
  }

  /// Print how many frames were presented, how fast, and the mouse motion seen.
  fn print_summary(&self) {
    let seconds = self.started.elapsed().as_secs_f64();
    println!(
      "presented {} frames in {:.2} s = {:.1} fps",
      self.frames,
      seconds,
      f64::from(self.frames) / seconds
    );
    println!(
      "raw mouse motion: ({:.1}, {:.1})",
      self.mouse_motion.0, self.mouse_motion.1
    );
  }
}

impl ApplicationHandler for App {
  /// Windows and surfaces are created here, not before the loop runs. On desktop this is
  /// called once at startup; on mobile, on every resume.
  fn resumed(&mut self, event_loop: &ActiveEventLoop) {
    if self.renderer.is_some() {
      return;
    }

    match self.create_renderer(event_loop) {
      Ok(renderer) => {
        renderer.window().request_redraw();
        self.renderer = Some(renderer);
        self.started = Instant::now();
      }
      Err(error) => self.fail(event_loop, error),
    }
  }

  fn window_event(&mut self, event_loop: &ActiveEventLoop, _window: WindowId, event: WindowEvent) {
    let Some(renderer) = self.renderer.as_mut() else {
      return;
    };

    match event {
      WindowEvent::CloseRequested
      | WindowEvent::KeyboardInput {
        event:
          KeyEvent {
            physical_key: PhysicalKey::Code(KeyCode::Escape),
            state: ElementState::Pressed,
            ..
          },
        ..
      } => event_loop.exit(),
      // Also sent after a scale-factor change and on entering or leaving fullscreen.
      WindowEvent::Resized(size) => renderer.resize(size),
      WindowEvent::RedrawRequested => {
        // Ask for the next frame straight away: a continuous game loop.
        renderer.window().request_redraw();
        match renderer.render() {
          Ok(true) => self.frames += 1,
          Ok(false) => {}
          Err(error) => self.fail(event_loop, error),
        }
      }
      _ => {}
    }
  }

  /// Raw input, not tied to a window. `MouseMotion` is unaccelerated mouse movement and keeps
  /// arriving while the cursor is locked.
  fn device_event(&mut self, _event_loop: &ActiveEventLoop, _device: DeviceId, event: DeviceEvent) {
    if let DeviceEvent::MouseMotion { delta } = event {
      self.mouse_motion.0 += delta.0;
      self.mouse_motion.1 += delta.1;
    }
  }

  fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
    if self
      .options
      .run_for
      .is_some_and(|limit| self.started.elapsed() >= limit)
    {
      event_loop.exit();
    }
  }

  fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
    self.print_summary();
  }
}
