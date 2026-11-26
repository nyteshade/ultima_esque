//! The pointer drag and scroll of one frame.

/// What the pointer did since the last frame: `takeLook()` in `renderer/input.js`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Look {
  /// Drag to the right, in pixels of pointer movement. Orbits the camera.
  pub dx: f64,
  /// Drag downward, in pixels of pointer movement. Raises the camera, so it looks down
  /// more steeply.
  pub dy: f64,
  /// Scroll, in the pixels a browser's wheel event counts (`deltaY`): positive zooms out.
  pub wheel: f64,
}
