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

  /// The same shape with each side `scale` times as long, rounded to whole pixels and at
  /// least one: the picture drawn at a share of the screen's size, to be brought up to it.
  #[must_use]
  pub fn scaled(&self, scale: f64) -> Self {
    let side = |pixels: u32| {
      let scaled = (f64::from(pixels) * scale).round().max(1.0);

      // A side of a picture is far below 2^32 pixels, and never above the screen's.
      #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive whole number no larger than the screen's side"
      )]
      let whole = scaled.min(f64::from(pixels)) as u32;

      whole
    };

    Self {
      format: self.format,
      width: side(self.width),
      height: side(self.height),
    }
  }
}
