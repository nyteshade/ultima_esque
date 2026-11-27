//! Give the cursor back to the desktop and show it.

use winit::error::ExternalError;
use winit::window::{CursorGrabMode, Window};

/// Lets the cursor of `window` go and shows it: the undoing of
/// [`grab_cursor`](super::grab_cursor::grab_cursor), and harmless where nothing was grabbed.
///
/// # Errors
///
/// The platform's reason, if it would not let go. The cursor is shown all the same.
pub(super) fn release_cursor(window: &Window) -> Result<(), ExternalError> {
  let released = window.set_cursor_grab(CursorGrabMode::None);

  window.set_cursor_visible(true);

  released
}
