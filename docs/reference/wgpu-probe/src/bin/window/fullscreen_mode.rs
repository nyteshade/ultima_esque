//! Whether and how the window fills the screen.

use winit::monitor::VideoModeHandle;
use winit::window::{Fullscreen, Window};

/// The three ways the window can sit on the screen.
#[derive(Clone, Copy)]
pub(crate) enum FullscreenMode {
  /// An ordinary window.
  Windowed,
  /// Fills the monitor the window is on, at the desktop's resolution. On macOS this is the
  /// usual choice for games: the window gets its own Space and task switching still works.
  Borderless,
  /// Takes over the monitor and changes its video mode. On macOS there is no task switching
  /// while it is active, and Wayland ignores the request.
  Exclusive,
}

impl FullscreenMode {
  /// Put `window` into this mode. `Exclusive` uses the monitor's largest, fastest video mode,
  /// and falls back to `Borderless` when the monitor reports no modes.
  pub(crate) fn apply(self, window: &Window) {
    let fullscreen = match self {
      Self::Windowed => None,
      // `None` means the monitor the window is on.
      Self::Borderless => Some(Fullscreen::Borderless(None)),
      Self::Exclusive => match best_video_mode(window) {
        Some(video_mode) => {
          println!("exclusive video mode: {video_mode}");
          Some(Fullscreen::Exclusive(video_mode))
        }
        None => {
          println!("no video modes reported, using borderless");
          Some(Fullscreen::Borderless(None))
        }
      },
    };
    window.set_fullscreen(fullscreen);
  }
}

/// The mode of the window's monitor with the most pixels and, among those, the highest
/// refresh rate. `None` when the monitor is unknown or reports no modes.
fn best_video_mode(window: &Window) -> Option<VideoModeHandle> {
  window.current_monitor()?.video_modes().max_by_key(|mode| {
    let size = mode.size();

    (
      u64::from(size.width) * u64::from(size.height),
      mode.refresh_rate_millihertz(),
    )
  })
}
