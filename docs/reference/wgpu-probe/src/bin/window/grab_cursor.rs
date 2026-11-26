//! Lock and hide the cursor.

use winit::window::{CursorGrabMode, Window};

use wgpu_probe::ProbeError;

/// Keep the cursor inside `window` and hide it, as a first-person camera needs.
///
/// No one grab mode works everywhere, so this tries `Locked` (the cursor stays put: macOS,
/// Windows, Wayland) and then `Confined` (the cursor stays inside the window: X11, Windows,
/// Wayland). Raw mouse motion keeps arriving as `DeviceEvent::MouseMotion` either way.
///
/// # Errors
/// [`ProbeError::CursorGrab`] when the platform supports neither mode. The cursor is then
/// left visible and free.
pub(crate) fn grab_cursor(window: &Window) -> Result<(), ProbeError> {
  window
    .set_cursor_grab(CursorGrabMode::Locked)
    .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined))
    .map_err(ProbeError::CursorGrab)?;
  // A grab does not hide the cursor.
  window.set_cursor_visible(false);

  Ok(())
}
