//! One frame of a window, between taking it from the display and handing it back.

/// The picture a window shows next: taken with `WindowSurface::acquire`, drawn into and shown
/// with `WindowSurface::present`. Dropping it instead shows nothing new.
pub struct WindowFrame {
  /// The display's texture for this frame.
  pub(super) texture: wgpu::SurfaceTexture,
  /// What a pass attaches.
  pub(super) view: wgpu::TextureView,
}
