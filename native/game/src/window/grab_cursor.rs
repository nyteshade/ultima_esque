//! Put the cursor in the middle of the window, keep it there and hide it, where the
//! platform can.

use winit::dpi::PhysicalPosition;
use winit::error::ExternalError;
use winit::window::{CursorGrabMode, Window};

/// How the platform keeps a grabbed cursor.
#[derive(Debug)]
enum Kept {
  /// The cursor stays put: macOS, Windows, Wayland.
  Locked,
  /// The cursor stays inside the window: X11, Windows, Wayland.
  Confined,
  /// The platform grabbed it in neither way. The cursor is left visible and free; raw mouse
  /// motion still arrives, but the cursor can leave the window.
  Unavailable(ExternalError),
}

/// How the cursor ended up after [`grab_cursor`]. A platform that cannot grab it, or cannot
/// move it, is not a failure: the program runs without, and says so.
#[derive(Debug)]
pub(super) struct CursorGrab {
  /// How it is kept.
  kept: Kept,
  /// Why it could not be put at the window's centre, where it could not.
  off_centre: Option<ExternalError>,
}

impl CursorGrab {
  /// True if the platform keeps the cursor in the window, either way.
  pub(super) fn could(&self) -> bool {
    !matches!(self.kept, Kept::Unavailable(_))
  }

  /// One line saying how the mouse will behave, for the log.
  pub(super) fn describe(&self) -> String {
    let place = match &self.off_centre {
      None => "put at the window's centre".to_owned(),
      Some(reason) => format!("left where it was (this platform cannot move it: {reason})"),
    };

    match &self.kept {
      Kept::Locked => format!("cursor: {place}, locked there and hidden"),
      Kept::Confined => format!("cursor: {place}, confined to the window and hidden"),
      Kept::Unavailable(reason) => format!(
        "cursor: {place}; this platform cannot lock or confine it ({reason}); running \
         without, so the cursor stays visible and can leave the window"
      ),
    }
  }
}

/// Puts the cursor at the centre of `window`'s picture.
fn centre_cursor(window: &Window) -> Result<(), ExternalError> {
  let size = window.inner_size();

  window.set_cursor_position(PhysicalPosition::new(
    f64::from(size.width) / 2.0,
    f64::from(size.height) / 2.0,
  ))
}

/// Puts the cursor at the centre of `window`, keeps it inside and hides it, as a mouse-look
/// camera needs, and says how that went. Call it only while `window` has the keyboard: a
/// cursor kept still while another window is in front sends every click and scroll to that
/// window.
///
/// The cursor is centred first because a lock keeps it wherever it is, which on macOS is a
/// place on the screen and not in the window: locked outside, it is over another program,
/// it is not hidden (the hidden cursor is the window's own, shown only over the window),
/// and the next click goes to that program and brings it in front of the game.
///
/// No one grab mode works everywhere, so this tries `Locked` and then `Confined`. Raw mouse
/// motion keeps arriving as `DeviceEvent::MouseMotion` either way, and when neither works.
pub(super) fn grab_cursor(window: &Window) -> CursorGrab {
  // Before the grab: on macOS moving the cursor ends a lock (winit's `set_cursor_position`
  // joins the mouse to the cursor again), so the order cannot be the other way round there.
  let centred = centre_cursor(window);

  let kept = match window.set_cursor_grab(CursorGrabMode::Locked) {
    Ok(()) => Kept::Locked,
    Err(_) => match window.set_cursor_grab(CursorGrabMode::Confined) {
      Ok(()) => Kept::Confined,
      Err(reason) => {
        return CursorGrab {
          kept: Kept::Unavailable(reason),
          off_centre: centred.err(),
        };
      }
    },
  };

  // Wayland moves a cursor only once it is locked, so where the first try was refused it is
  // made again now. Where the first try worked (macOS among them) this does not run.
  let off_centre = centred.err().and_then(|_| centre_cursor(window).err());

  // A grab does not hide the cursor.
  window.set_cursor_visible(false);

  CursorGrab { kept, off_centre }
}
