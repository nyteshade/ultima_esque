//! The part of the world a camera sees.

use glam::{Vec3, Vec4};

use super::camera::Camera;
use crate::narrow::narrow;

/// The faces that bound the view: left, right, bottom, top and near. The view has no far face
/// (see `NEAR_METERS` in camera.rs).
const FACES: usize = 5;

/// The space a camera sees, for leaving out what it cannot.
///
/// Like the camera's matrix it works relative to the camera's place on the map: x meters east
/// of the camera, y meters above sea level, z meters south of the camera.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frustum {
  /// One plane per face as (a, b, c, d): a point is on the inner side when
  /// `a*x + b*y + c*z + d` is zero or more.
  planes: [Vec4; FACES],
}

impl Frustum {
  /// The space `camera` sees in a picture whose width over height is `aspect`.
  #[must_use]
  pub fn new(camera: &Camera, aspect: f64) -> Self {
    let matrix = camera.view_projection(aspect);
    let (x, y, z, w) = (matrix.row(0), matrix.row(1), matrix.row(2), matrix.row(3));

    // A point is in view when its clip coordinates satisfy -w <= x <= w, -w <= y <= w and
    // z <= w (depth is reversed, so z = w is the near face). Each is one row sum or difference.
    // Each plane is scaled so its (a, b, c) is one meter long: `a*x + b*y + c*z + d` is
    // then how far inside the face a point is, in meters, which `intersects_ball` needs.
    Self {
      planes: [w + x, w - x, w + y, w - y, w - z].map(|plane| plane / plane.truncate().length()),
    }
  }

  /// Whether any part of a box may be in view. `low` and `high` are opposite corners, each as
  /// x, y, z, with every entry of `low` at most that of `high`.
  ///
  /// Never says no to a box that is in view. It can say yes to a box just outside a corner of
  /// the view, which costs a little drawing and nothing else.
  #[must_use]
  pub fn intersects_box(&self, low: [f64; 3], high: [f64; 3]) -> bool {
    let low = Vec3::from(low.map(narrow));
    let high = Vec3::from(high.map(narrow));

    self.planes.iter().all(|plane| {
      // The corner furthest along the plane's inward direction: if even that is outside, the
      // whole box is.
      let normal = plane.truncate();
      let furthest = Vec3::select(normal.cmpge(Vec3::ZERO), high, low);

      normal.dot(furthest) + plane.w >= 0.0
    })
  }

  /// Whether any part of a ball may be in view: `center` as x, y, z and `radius` in
  /// meters. Never says no to a ball that is in view; it can say yes to one just outside a
  /// corner of the view.
  #[must_use]
  pub fn intersects_ball(&self, center: [f32; 3], radius: f32) -> bool {
    let center = Vec3::from(center);

    self
      .planes
      .iter()
      .all(|plane| plane.truncate().dot(center) + plane.w >= -radius)
  }
}
