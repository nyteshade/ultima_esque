//! Where the camera is and what it looks at.

/// The camera for one frame. Positions are in meters: x east, y up from sea level, z
/// south, not wrapped.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraView {
  /// Where the camera is.
  pub position: [f64; 3],
  /// The point the camera is aimed at.
  pub look_at: [f64; 3],
}
