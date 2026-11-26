//! Where a model is looked at from.

use models::Vec3;

/// A way of looking at a model: from a direction, with everything above a height cut
/// away so a building can be looked into.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct View {
  /// Compass bearing the camera stands at, in degrees: 0 looks from the south (at the
  /// model's front), 90 from the east.
  pub(crate) yaw: f64,
  /// How far above level the camera stands, in degrees: 90 looks straight down.
  pub(crate) pitch: f64,
  /// Nothing above this height is drawn, in metres.
  pub(crate) cut: f64,
}

impl View {
  /// The three directions of the picture: to the right, up the picture, and from the
  /// camera into the scene.
  pub(crate) fn axes(&self) -> (Vec3, Vec3, Vec3) {
    let (yaw, pitch) = (self.yaw.to_radians(), self.pitch.to_radians());
    let toward_camera = Vec3::new(
      yaw.sin() * pitch.cos(),
      pitch.sin(),
      yaw.cos() * pitch.cos(),
    );
    let into = -toward_camera;
    // Looking straight down there is no "right" square to the vertical; take the one a
    // level camera at this bearing would have.
    let right = Vec3::Y
      .cross(toward_camera)
      .unit_or(Vec3::new(yaw.cos(), 0.0, -yaw.sin()));

    (right, toward_camera.cross(right), into)
  }
}
