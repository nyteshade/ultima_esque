//! What the window is to do with the mouse after a cue.

/// What the window must do after a [`MouseCue`](super::MouseCue), as
/// [`MouseHold::cue`](super::MouseHold::cue) decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseAction {
  /// Put the cursor at the window's centre, keep it there and hide it: the mouse now turns
  /// the camera.
  Take,
  /// Let the cursor go and show it, because another window has the keyboard and mouse.
  Free,
  /// Let the cursor go and show it because the player asked with Escape, and say how to go
  /// on and how to quit.
  Pause,
  /// Say, this once, that the mouse buttons do nothing yet. The click is used up either way.
  SayUnbound,
  /// End the run.
  Quit,
  /// Nothing. A click is still used up: it never reaches anything else.
  Nothing,
}
