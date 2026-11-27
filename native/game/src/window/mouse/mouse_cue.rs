//! What can happen to the window that changes who has the mouse.

/// Something that happened to the window which may change whether the game holds the mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseCue {
  /// The window became the one the keyboard and mouse speak to.
  FocusGained,
  /// Another window took the keyboard and mouse.
  FocusLost,
  /// A mouse button went down inside the window.
  Click,
  /// Escape was pressed.
  Escape,
}
