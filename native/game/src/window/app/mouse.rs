//! Carrying out what the mouse rule decides, on the real window.

use winit::event_loop::ActiveEventLoop;

use super::app::App;
use crate::window::grab_cursor::grab_cursor;
use crate::window::mouse::{MouseAction, MouseCue};
use crate::window::release_cursor::release_cursor;

/// What is said when Escape lets the mouse go. The picture has only digits to write with,
/// so this goes to the log, and the cursor coming back into view is the sign on screen.
const PAUSE_LINE: &str = "mouse: let go with Escape, and the world runs on. Click in the window to go on; Escape \
                          again quits";

/// What is said the first time a mouse button is pressed while the game holds the mouse.
const UNBOUND_LINE: &str = "mouse: the buttons do nothing yet; the click was taken by the game and went nowhere \
                            else";

impl App<'_> {
  /// Tells the mouse rule what happened and does what it decides: takes the mouse, lets it
  /// go, or ends the run.
  pub(super) fn mouse_cue(&mut self, event_loop: &ActiveEventLoop, cue: MouseCue) {
    let action = self.mouse.cue(cue);
    let Some(session) = self.session.as_ref() else {
      return;
    };

    match action {
      MouseAction::Take => {
        let grab = grab_cursor(&session.window);

        if self.mouse.took(grab.could()) {
          println!("{}", grab.describe());
        }
      }
      MouseAction::Free | MouseAction::Pause => {
        match release_cursor(&session.window) {
          Ok(()) => println!("cursor: let go and shown"),
          Err(reason) => println!("cursor: shown, but the platform would not let it go ({reason})"),
        }

        if action == MouseAction::Pause {
          println!("{PAUSE_LINE}");
        }
      }
      MouseAction::SayUnbound => println!("{UNBOUND_LINE}"),
      MouseAction::Quit => event_loop.exit(),
      MouseAction::Nothing => {}
    }
  }

  /// Says whether the window has the keyboard and mouse, for the log: `when` is what just
  /// happened.
  pub(super) fn say_focus(&self, when: &str) {
    if let Some(session) = &self.session {
      println!(
        "focus: {when}: the window {} the keyboard and mouse",
        if session.window.has_focus() {
          "has"
        } else {
          "does not have"
        }
      );
    }
  }
}
