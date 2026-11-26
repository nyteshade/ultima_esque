//! The refresh rate of the system's main display, asked without opening a window.

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::WindowId;

/// Asks the event loop for the main display's rate the moment the loop starts, then stops it.
#[derive(Debug, Default)]
struct Asker {
  /// What the display said, in millihertz.
  millihertz: Option<u32>,
}

impl ApplicationHandler for Asker {
  fn resumed(&mut self, event_loop: &ActiveEventLoop) {
    // The main display; where the system names none, the first it lists.
    self.millihertz = event_loop
      .primary_monitor()
      .or_else(|| event_loop.available_monitors().next())
      .and_then(|monitor| monitor.refresh_rate_millihertz());
    event_loop.exit();
  }

  fn window_event(
    &mut self,
    _event_loop: &ActiveEventLoop,
    _window: WindowId,
    _event: WindowEvent,
  ) {
    // No window is opened, so no event of one arrives.
  }
}

/// The refresh rate of the system's main display in millihertz, as winit reports it, or
/// `None` when there is no display to ask (a machine with none attached, a session with no
/// window system) or it does not say. No window is opened.
///
/// winit makes one event loop a process, so this is for a run that opens no window of its
/// own: the bench with no window. On macOS it must be called on the main thread.
#[must_use]
pub fn main_display_millihertz() -> Option<u32> {
  let mut builder = EventLoop::builder();

  // On macOS a program with an event loop is given a place in the Dock and the keyboard's
  // attention; this one only asks a question, and must take neither from whoever is at the
  // machine.
  #[cfg(target_os = "macos")]
  {
    use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};

    builder.with_activation_policy(ActivationPolicy::Prohibited);
  }

  let event_loop = builder.build().ok()?;
  let mut asker = Asker::default();

  event_loop.run_app(&mut asker).ok()?;

  asker.millihertz
}
