//! Lock and hide the cursor, where the platform can.

use winit::window::{CursorGrabMode, Window};

/// How the cursor ended up after [`grab_cursor`]. A platform that cannot grab it is not a
/// failure: the program runs without, and says so.
#[derive(Debug)]
pub(super) enum CursorGrab {
  /// The cursor stays put and is hidden: macOS, Windows, Wayland.
  Locked,
  /// The cursor stays inside the window and is hidden: X11, Windows, Wayland.
  Confined,
  /// The platform grabbed it in neither way. The cursor is left visible and free; raw mouse
  /// motion still arrives, but the cursor can leave the window.
  Unavailable(winit::error::ExternalError),
}

impl CursorGrab {
  /// One line saying how the mouse will behave, for the log.
  pub(super) fn describe(&self) -> String {
    match self {
      Self::Locked => "cursor: locked to the window and hidden".to_owned(),
      Self::Confined => "cursor: confined to the window and hidden".to_owned(),
      Self::Unavailable(reason) => format!(
        "cursor: this platform cannot lock or confine it ({reason}); running without, so the \
         cursor stays visible and can leave the window"
      ),
    }
  }
}

/// Keeps the cursor inside `window` and hides it, as a mouse-look camera needs, and says how
/// that went.
///
/// No one grab mode works everywhere, so this tries `Locked` and then `Confined`. Raw mouse
/// motion keeps arriving as `DeviceEvent::MouseMotion` either way, and when neither works.
pub(super) fn grab_cursor(window: &Window) -> CursorGrab {
  let grab = match window.set_cursor_grab(CursorGrabMode::Locked) {
    Ok(()) => CursorGrab::Locked,
    Err(_) => match window.set_cursor_grab(CursorGrabMode::Confined) {
      Ok(()) => CursorGrab::Confined,
      Err(reason) => return CursorGrab::Unavailable(reason),
    },
  };

  // A grab does not hide the cursor.
  window.set_cursor_visible(false);

  grab
}
