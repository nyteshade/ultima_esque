//! The size and format of what a scene is drawn into.

/// What a [`crate::Scene`] must know about its target, a window's surface or an offscreen
/// picture, to draw into it. Handed out by the target, so the two always agree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetShape {
  /// The target's colour format. Pipelines are built for exactly this.
  pub(crate) format: wgpu::TextureFormat,
  /// Width, in pixels. At least 1.
  pub width: u32,
  /// Height, in pixels. At least 1.
  pub height: u32,
}

impl TargetShape {
  /// The picture's width over its height.
  #[must_use]
  pub fn aspect(&self) -> f64 {
    f64::from(self.width) / f64::from(self.height)
  }
}
